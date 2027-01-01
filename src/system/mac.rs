//! Murmur on the Mac.

mod bubble;
mod hot;
mod launch;
mod menu;
pub mod probe;
#[cfg(debug_assertions)]
pub mod try_out;
mod window;
mod write;

use std::{
    cell::RefCell,
    path::PathBuf,
    ptr::NonNull,
    time::{Duration, Instant},
};

use block2::RcBlock;
use objc2::{
    MainThreadMarker,
    rc::Retained,
    runtime::{AnyObject, ProtocolObject},
};
use objc2_app_kit::{
    NSApplication, NSApplicationActivationPolicy, NSEvent, NSEventMask, NSEventType,
    NSRunningApplication, NSWorkspace,
};
use objc2_core_graphics::{CGEventFlags, CGEventSource, CGEventSourceStateID};
use objc2_foundation::{NSBundle, NSRunLoop, NSRunLoopCommonModes, NSTimer};

use crate::{
    app::{App, Places},
    page::{self, Around, Ask, System},
    shortcut::{GLOBE, KEY, Shortcut},
};

pub const NO_SOUND: &str = "I hear nothing. Allow Murmur in System Settings, Microphone.";
const CONTROL: &str = "Allow Murmur in System Settings, Accessibility.";
const PASSWORD: &str = "A password is being typed, so I do not listen.";
const MOVED: &str = "Typing stopped because the active app changed.";
const FRAME: f64 = 0.03;

/// The shortcuts to choose from. The user can have any other.
pub const SHORTCUTS: [&str; 4] = ["control+option", "right-option", "right-command", "fn"];

#[link(name = "Carbon", kind = "framework")]
unsafe extern "C" {
    fn IsSecureEventInputEnabled() -> u8;
}

fn home() -> PathBuf {
    std::env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_default()
}

/// All in one folder of the user's own.
pub fn places() -> Places {
    let folder = home().join("Library/Application Support/Murmur");
    // To try things without touching the user's own.
    #[cfg(debug_assertions)]
    let folder = std::env::var_os("MURMUR_FOLDER").map_or(folder, PathBuf::from);
    Places {
        settings: folder.join("settings.txt"),
        words: folder.join("words.json"),
        languages: folder.join("languages"),
    }
}

/// All that lives on the first thread.
struct Mac {
    app: App,
    start: Instant,
    /// Runs only while something happens.
    timer: Option<Retained<NSTimer>>,
    monitor: Option<Retained<AnyObject>>,
    /// The same for keys pressed in Murmur's own window.
    _own: Option<Retained<AnyObject>>,
    /// The shortcut that macOS keeps for Murmur, if it has a key of its own.
    hot: Option<(Shortcut, Option<hot::Hot>)>,
    bubble: bubble::Bubble,
    menu: menu::Menu,
    /// Made when it is first opened.
    window: Option<window::Window>,
    check: Option<std::thread::JoinHandle<&'static str>>,
    writer: write::Writer,
    /// The program that the words go to, from the first word on.
    front: Option<i32>,
    typing_error: Option<&'static str>,
    hot_down: bool,
    modifiers: ModifierState,
    _fallback: Option<Retained<NSTimer>>,
}

thread_local! {
    static MAC: RefCell<Option<Mac>> = const { RefCell::new(None) };
}

fn with<T>(what: impl FnOnce(&mut Mac) -> T) -> Option<T> {
    // Nothing in here waits for macOS to call us again, but if it does, that
    // call is let go.
    MAC.with(|mac| mac.try_borrow_mut().ok()?.as_mut().map(what))
}

impl Mac {
    fn now(&self) -> Duration {
        self.start.elapsed()
    }

    fn note(&mut self, words: &str) {
        let now = self.now();
        self.app.note(words, now);
        self.wake();
    }

    /// Look at the keys and draw, until nothing happens any more.
    fn wake(&mut self) {
        if self.timer.is_none() && self.app.busy() {
            self.timer = Some(every(FRAME, || {
                with(Mac::frame);
            }));
        }
    }

    fn stop_typing(&mut self, reason: &'static str) {
        if self.front.take().is_some() {
            self.writer.stop();
            self.typing_error = Some(reason)
        }
    }
    fn frame(&mut self) {
        let now = self.now();
        if NSEvent::pressedMouseButtons() != 0 {
            self.app.click();
        }
        let held = if matches!(self.hot, Some((_, Some(_)))) {
            self.hot_down
        } else {
            self.modifiers.held(
                &self.app.shortcut(),
                now,
                shortcut_down(&self.app.shortcut()),
            )
        };
        self.app.keys(held, now);
        let heard = self.app.hears();
        let front = front();
        // Then the words are for Murmur's own window.
        let ours = self.app.by_hand() || front == Some(std::process::id() as i32);
        let words = self.app.tick(now, || ready(ours));
        if self.app.hears() && !heard {
            self.typing_error = None;
            self.front = front.filter(|_| !ours);
            if let Some(pid) = self.front {
                self.writer.start(pid)
            } else if !ours {
                self.typing_error =
                    Some("No active editor. Click a text field before using the shortcut.")
            }
        }
        if let Some(pid) = self.front {
            let cause = if secret() {
                Some(PASSWORD)
            } else if front.is_some_and(|current| current != pid) {
                Some(MOVED)
            } else if NSEvent::pressedMouseButtons() != 0 {
                Some("Mouse pressed. Place the cursor before starting dictation.")
            } else {
                self.writer.failure()
            };
            if let Some(reason) = cause {
                self.stop_typing(reason)
            }
        }
        let finished = words.is_some() && !self.app.hears() && !self.app.ends();
        if let (Some(delta), Some(pid)) = (words, self.front) {
            self.writer.write(pid, delta);
        }
        if !self.app.hears() && !self.app.ends() {
            if self.front.take().is_some() {
                if finished {
                    self.writer.finish()
                } else {
                    self.writer.stop()
                }
            }
            if let Some(reason) = self.typing_error.take().or_else(|| self.writer.failure()) {
                self.app.note(reason, now)
            }
        }
        for a in std::mem::take(&mut self.app.actions) {
            let mut launch = std::process::Command::new("/usr/bin/open");
            match a.id.as_str() {
                "copy" if !a.value.is_empty() => {
                    menu::copy(&a.value);
                    continue;
                }
                "calculator" => {
                    launch.args(["-b", "com.apple.calculator"]);
                }
                "settings" => {
                    launch.args(["-b", "com.apple.systempreferences"]);
                }
                "files" => {
                    launch.args(["-b", "com.apple.finder"]);
                }
                "url" if crate::rules::valid_url(&a.value) => {
                    launch.arg(&a.value);
                }
                "app" => {
                    launch.args(["-b", &a.value]);
                }
                _ => {
                    self.app.note("Action unavailable", now);
                    continue;
                }
            }
            match launch.spawn() {
                Ok(mut child) => {
                    std::thread::spawn(move || {
                        let _ = child.wait();
                    });
                }
                Err(_) => self.app.note("Could not open target", now),
            }
        }
        let shown = self.app.shown().filter(|_| !(ours && self.visible()));
        self.bubble
            .show(shown.as_ref().filter(|_| self.app.profile.overlay));
        self.menu.hears(self.app.hears());
        self.show();
        if !self.app.busy()
            && let Some(timer) = self.timer.take()
        {
            timer.invalidate();
        }
    }

    fn visible(&self) -> bool {
        self.window.as_ref().is_some_and(window::Window::visible)
    }

    /// Tell the page what is new.
    fn show(&mut self) {
        let news = self.app.news();
        if let Some(window) = &mut self.window {
            for one in news {
                window.tell(&one);
            }
            window.live(page::live(&self.app));
        }
    }

    fn open(&mut self, mtm: MainThreadMarker) {
        let window = self.window.get_or_insert_with(|| {
            let window = window::Window::new(mtm);
            window.look(&self.app.settings.look);
            window
        });
        window.open();
        self.refresh();
    }

    /// Show the choices as they are now.
    fn refresh(&mut self) {
        self.take_keys();
        self.menu.look(self.app.settings.on);
        if let Some(window) = &self.window {
            window.look(&self.app.settings.look);
            let choices = page::choices(&self.app, &around());
            window.tell(&serde_json::json!({ "choices": choices }));
        }
    }

    /// Have macOS keep the shortcut for Murmur, or give it back.
    fn take_keys(&mut self) {
        let keys = self.app.takes_keys().then(|| self.app.shortcut());
        if self.hot.as_ref().map(|(keys, _)| *keys) == keys {
            return;
        }
        // The old one first.
        self.hot_down = false;
        self.modifiers = ModifierState::default();
        self.hot = None;
        self.hot = keys.map(|keys| (keys, hot::Hot::new(&keys)));
        if let Some((keys, None)) = &self.hot
            && keys.code().is_some()
        {
            self.note("Another program has these keys. Choose others.");
        }
    }

    /// The shortcut's own key went down, with all that belongs to it.
    fn pressed(&mut self, down: bool) {
        self.hot_down = down;
        self.app.keys(down, self.now());
        self.wake();
    }

    fn keys_changed(&mut self, event: &NSEvent) {
        // Which key it was is not asked, only whether it is Escape.
        if event.r#type() == NSEventType::KeyDown {
            const ESCAPE: u16 = 53;
            if self.app.shortcut().code() != Some(event.keyCode()) {
                self.stop_typing("Manual typing detected. External dictation stopped.");
                self.app.other_key(event.keyCode() == ESCAPE);
            }
        } else {
            // As they were then: a short press may be over by now.
            let flags = event.modifierFlags().0 as u64;
            let code = event.keyCode();
            let keys = self.app.shortcut();
            if keys.code().is_none() {
                let now = self.now();
                let down = self
                    .modifiers
                    .changed(&keys, CGEventFlags(flags), code, now);
                self.app.keys(down, now);
            }
        }
        self.wake();
    }

    /// The keys can be seen as soon as Accessibility is allowed.
    fn watch(&mut self) -> bool {
        if self.monitor.is_none() && write::allowed() {
            let block = RcBlock::new(|event: NonNull<NSEvent>| {
                // SAFETY: macOS gives a live event.
                let event = unsafe { event.as_ref() };
                // What Murmur writes comes by here too.
                if !write::is_ours(event) {
                    with(|mac| mac.keys_changed(event));
                }
            });
            self.monitor = NSEvent::addGlobalMonitorForEventsMatchingMask_handler(KEYS, &block);
        }
        self.monitor.is_some()
    }
}

const KEYS: NSEventMask = NSEventMask(NSEventMask::FlagsChanged.0 | NSEventMask::KeyDown.0);

/// The shortcut also works in Murmur's own window, with no permission.
fn watch_own() -> Option<Retained<AnyObject>> {
    let block = RcBlock::new(|event: NonNull<NSEvent>| {
        // SAFETY: macOS gives a live event.
        with(|mac| mac.keys_changed(unsafe { event.as_ref() }));
        event.as_ptr()
    });
    // SAFETY: each event is given back as it came.
    unsafe { NSEvent::addLocalMonitorForEventsMatchingMask_handler(KEYS, &block) }
}

fn around() -> Around {
    Around {
        name: "mac",
        mic: menu::microphone(),
        typing: write::allowed(),
        shortcuts: &SHORTCUTS,
        starts: menu::starts_with_computer(),
        missing: menu::missing().map(|(what, _)| what),
    }
}

/// The window was closed. If the user spoke into it, what was said is still
/// written.
fn closed() {
    with(|mac| {
        if mac.app.by_hand() {
            mac.app.ask(Ask::End, mac.now());
        }
        mac.app.record(false);
        mac.take_keys();
        mac.wake();
    });
}

/// The user did something on the page.
fn asked(text: &str) {
    match text {
        r#"{"do":"checktyping"}"# => {
            with(|mac| {
                if mac.check.is_none() && !mac.app.hears() && !mac.app.ends() {
                    mac.check = Some(std::thread::spawn(probe::run));
                } else if let Some(w) = &mac.window {
                    w.tell(&serde_json::json!({"typingCheck":"Finish the current recording or check first."}))
                }
            });
            return;
        }
        r#"{"do":"micaccess"}"# => {
            if menu::microphone_refused() {
                menu::allow("Privacy_Microphone")
            } else {
                menu::ask_microphone()
            }
            return;
        }
        r#"{"do":"typingaccess"}"# => {
            menu::allow("Privacy_Accessibility");
            return;
        }
        _ => {}
    }
    let Ok(ask) = serde_json::from_str::<Ask>(text) else {
        return;
    };
    let ready = matches!(ask, Ask::Ready);
    let chosen = matches!(
        ask,
        Ask::Complete
            | Ask::Language { .. }
            | Ask::Auto
            | Ask::Get { .. }
            | Ask::On
            | Ask::Free
            | Ask::Record { .. }
            | Ask::Shortcut { .. }
            | Ask::Microphone { .. }
            | Ask::Look { .. }
    );
    let left = with(|mac| {
        let left = mac.app.ask(ask, mac.now());
        if ready && let Some(window) = &mut mac.window {
            // All of it is new to the page.
            mac.app.news();
            window.begin(page::all(&mac.app, &around()));
        }
        if chosen {
            mac.refresh();
        }
        mac.wake();
        mac.show();
        left
    });
    // Outside, as macOS may call us again in these.
    match left.flatten() {
        None => {}
        Some(System::Copy { text }) => menu::copy(&text),
        Some(System::Start) => {
            menu::start_with_computer(!menu::starts_with_computer());
            with(|mac| mac.refresh());
        }
        Some(System::Allow) => menu::allow_next(),
        Some(System::Drag) => {
            let window = with(|mac| mac.window.as_ref().map(window::Window::itself));
            if let Some(window) = window.flatten() {
                window::drag(&window);
            }
        }
        Some(System::Quit) => {
            if let Some(mtm) = MainThreadMarker::new() {
                NSApplication::sharedApplication(mtm).terminate(None);
            }
        }
    }
}

fn every(seconds: f64, what: impl Fn() + 'static) -> Retained<NSTimer> {
    let block = RcBlock::new(move |_: NonNull<NSTimer>| what());
    // SAFETY: made and called on the first thread only.
    unsafe {
        let timer = NSTimer::timerWithTimeInterval_repeats_block(seconds, true, &block);
        // Also while a menu is open.
        NSRunLoop::currentRunLoop().addTimer_forMode(&timer, NSRunLoopCommonModes);
        timer
    }
}

/// For the left and the right Control, Option, Shift and Command: its bit in
/// an event, and its number on the keyboard.
const SIDES: [u64; 8] = [0x1, 0x2000, 0x20, 0x40, 0x2, 0x4, 0x8, 0x10];
const CODES: [u16; 8] = [59, 62, 58, 61, 56, 60, 55, 54];

/// What is held, as `Shortcut` counts it. `down`: whether the one at this
/// place of `SIDES` is.
fn hand(flags: CGEventFlags, down: impl Fn(usize) -> bool) -> u16 {
    let kinds = [
        CGEventFlags::MaskControl,
        CGEventFlags::MaskAlternate,
        CGEventFlags::MaskShift,
        CGEventFlags::MaskCommand,
    ];
    let mut hand = 0;
    for (place, kind) in kinds.into_iter().enumerate() {
        if flags & kind == kind {
            let left = u16::from(down(2 * place));
            let right = u16::from(down(2 * place + 1));
            // One that a program made has no side.
            let side = (left | right << 1).max(1);
            hand |= side << (2 * place);
        }
    }
    if flags & CGEventFlags::MaskSecondaryFn == CGEventFlags::MaskSecondaryFn {
        hand |= GLOBE;
    }
    hand
}

// Some keyboards send only the generic Option flag. Preserve the side
// identified by flagsChanged until release, even when HID polling lags.
#[derive(Default)]
struct ModifierState {
    last: Option<(bool, Duration)>,
    side: Option<usize>,
}
impl ModifierState {
    fn changed(&mut self, keys: &Shortcut, flags: CGEventFlags, code: u16, now: Duration) -> bool {
        self.side = CODES.iter().position(|&c| c == code);
        let bits = hand(flags, |i| {
            let pair = i & !1;
            if flags.0 & (SIDES[pair] | SIDES[pair + 1]) == 0 {
                self.side == Some(i)
            } else {
                flags.0 & SIDES[i] != 0
            }
        });
        let down = keys.held(bits);
        self.last = Some((down, now));
        down
    }

    fn held(&self, keys: &Shortcut, now: Duration, polled: bool) -> bool {
        if keys.code().is_some() {
            return polled;
        }
        if let Some((down, at)) = self.last {
            if now.saturating_sub(at) < Duration::from_millis(if down { 210 } else { 60 }) {
                return down;
            }
            if down && !polled {
                let f = CGEventFlags(NSEvent::modifierFlags_class().0 as u64);
                return keys.held(hand(f, |i| self.side == Some(i)));
            }
        }
        polled
    }
}

fn shortcut_down(keys: &Shortcut) -> bool {
    for state in [
        CGEventSourceStateID::CombinedSessionState,
        CGEventSourceStateID::HIDSystemState,
    ] {
        let flags = CGEventSource::flags_state(state);
        let mut bits = hand(flags, |i| {
            let pair = i & !1;
            if flags.0 & (SIDES[pair] | SIDES[pair + 1]) != 0 {
                flags.0 & SIDES[i] != 0
            } else {
                CGEventSource::key_state(state, CODES[i])
            }
        });
        if keys
            .code()
            .is_some_and(|code| CGEventSource::key_state(state, code))
        {
            bits |= KEY;
        }
        if keys.held(bits) {
            return true;
        }
    }
    false
}

#[test]
fn right_option_survives_generic_flags_and_stale_poll() {
    let mut m = ModifierState::default();
    let k = Shortcut::chosen("right-option");
    let alt = CGEventFlags::MaskAlternate;
    assert!(!m.changed(&k, alt, 58, Duration::ZERO));
    assert!(m.changed(&k, alt, 61, Duration::ZERO));
    assert!(m.held(&k, Duration::from_millis(150), false));
    assert!(!m.changed(&k, CGEventFlags::empty(), 61, Duration::from_secs(1)));
    assert!(!m.held(&k, Duration::from_millis(1030), true));
}

fn secret() -> bool {
    // SAFETY: a plain question.
    unsafe { IsSecureEventInputEnabled() != 0 }
}

/// Why it may not hear now. `ours`: the words stay in Murmur's window.
fn ready(ours: bool) -> Result<(), String> {
    if !ours && secret() {
        return Err(PASSWORD.into());
    }
    if menu::microphone() == 0 {
        menu::ask_microphone();
        return Err("Allow the microphone, then try again.".into());
    }
    if menu::microphone_refused() {
        return Err(NO_SOUND.into());
    }
    Ok(())
}

#[cfg(test)]
fn commit(has_output: bool, hearing: bool, ending: bool, local: bool) -> bool {
    has_output && !hearing && !ending && !local
}
#[test]
fn session_completes_only_after_final_result() {
    assert!(commit(true, false, false, false));
    assert!(!commit(true, true, false, false));
    assert!(!commit(true, false, true, false));
    assert!(!commit(true, false, false, true));
    assert!(!commit(false, false, false, false));
}
fn front() -> Option<i32> {
    let app = NSWorkspace::sharedWorkspace().frontmostApplication()?;
    Some(app.processIdentifier())
}

/// This one takes the place of a Murmur that runs from another folder, as an
/// older one does after an update.
fn end_others() {
    let Some(id) = NSBundle::mainBundle().bundleIdentifier() else {
        return;
    };
    let ours = std::process::id() as i32;
    let others = || {
        let all = NSRunningApplication::runningApplicationsWithBundleIdentifier(&id);
        all.iter()
            .filter(|one| one.processIdentifier() != ours)
            .collect::<Vec<_>>()
    };
    for one in others() {
        one.terminate();
    }
    for _ in 0..30 {
        if others().is_empty() {
            return;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    for one in others() {
        one.forceTerminate();
    }
}

pub fn run() {
    let mtm = MainThreadMarker::new().expect("main runs on the first thread");
    end_others();
    let application = NSApplication::sharedApplication(mtm);
    // No icon in the Dock until its window is opened.
    application.setActivationPolicy(NSApplicationActivationPolicy::Accessory);
    let start = launch::Start::new(mtm);
    application.setDelegate(Some(ProtocolObject::from_ref(&*start)));
    application.run();
}

/// Only once macOS is done with starting us: an icon made before that is
/// never shown.
fn launched(mtm: MainThreadMarker) {
    // Optional launch diagnostic, never emits audio, text or the active window.
    if std::env::args().any(|arg| arg == "--report-access") {
        use std::io::Write;
        let _ = writeln!(
            std::io::stdout().lock(),
            "Microphone={} Accessibility={}",
            menu::microphone() == 3,
            write::allowed()
        );
    }
    write::debug(&format!(
        "launch: accessibility={} post_events={}",
        write::allowed(),
        write::post_allowed()
    ));
    if !write::allowed() {
        write::ask();
    }
    let paths = places();
    let app = App::new(paths);

    let mut mac = Mac {
        app,
        start: Instant::now(),
        timer: None,
        monitor: None,
        _own: watch_own(),
        hot: None,
        bubble: bubble::Bubble::new(mtm),
        menu: menu::Menu::new(mtm),
        window: None,
        check: None,
        writer: write::Writer::new(),
        front: None,
        typing_error: None,
        hot_down: false,
        modifiers: ModifierState::default(),
        _fallback: None,
    };
    // Startup at login is opt-in.
    mac.menu.look(mac.app.settings.on);
    mac.take_keys();
    let quiet = mac.app.settings.known && std::env::args().any(|word| word == "--quiet");
    let seen = mac.watch();
    // A global monitor can miss flagsChanged events. Check only the registered
    // modifier combination, never the user's typed characters.
    mac._fallback = Some(every(0.045, || {
        with(|mac| {
            if mac.timer.is_none()
                && let Some(reason) = mac.writer.failure()
            {
                mac.note(reason);
            }
            if mac.timer.is_none()
                && mac.app.takes_keys()
                && mac.app.shortcut().code().is_none()
                && shortcut_down(&mac.app.shortcut())
            {
                mac.pressed(true);
            }
        });
    }));
    if !quiet {
        mac.open(mtm);
    } else if seen {
        hello(&mut mac);
    } else {
        mac.note(CONTROL);
    }
    mac.wake();
    #[cfg(debug_assertions)]
    try_out::pictures();
    MAC.with(|all| *all.borrow_mut() = Some(mac));
    let last = std::cell::Cell::new(None);
    let _ = every(0.8, move || {
        with(|mac| {
            if mac.check.as_ref().is_some_and(|j| j.is_finished())
                && let Some(j) = mac.check.take()
            {
                let result = j.join().unwrap_or("Check failed.");
                if let Some(w) = &mac.window {
                    w.tell(&serde_json::json!({"typingCheck":result}))
                }
            }
        });
        let state = (menu::microphone(), write::allowed());
        if last.replace(Some(state)) != Some(state) {
            with(|mac| {
                mac.watch();
                mac.refresh();
            });
        }
    });
}

/// The user opened Murmur while it runs.
fn opened_again(mtm: MainThreadMarker) {
    with(|mac| mac.open(mtm));
}

fn hello(mac: &mut Mac) {
    mac.note(&format!("Murmur is ready. {}.", mac.app.how()));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_side_of_a_key_is_seen() {
        let seen = |kinds: CGEventFlags, bits: u64| {
            let flags = CGEventFlags(kinds.0 | bits);
            hand(flags, |place| flags.0 & SIDES[place] != 0)
        };
        let (option, control) = (CGEventFlags::MaskAlternate, CGEventFlags::MaskControl);
        let held = |name, hand| Shortcut::chosen(name).held(hand);
        assert!(held("right-option", seen(option, 0x40)));
        assert!(!held("right-option", seen(option, 0x20)));
        assert!(held("left-option", seen(option, 0x20)));
        assert!(held("control+option", seen(control | option, 0x2020)));
        // Made by a program, with no side.
        assert!(held("option", seen(option, 0)));
        assert!(held("fn", seen(CGEventFlags::MaskSecondaryFn, 0)));
        assert_eq!(seen(CGEventFlags::empty(), 0x20), 0);
    }
}

#[cfg(all(test, debug_assertions))]
#[test]
fn right_option_streams_bengali_then_commits_once() {
    // Run with a private environment, so other tests never switch audio inputs.
    let wav = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/sound/1.wav");
    if std::env::var_os("MURMUR_TEST_CHILD").is_none() {
        let status = std::process::Command::new(std::env::current_exe().unwrap())
            .arg("right_option_streams_bengali_then_commits_once")
            .env("MURMUR_TEST_CHILD", "1")
            .env("MURMUR_SOUND", &wav)
            .status()
            .unwrap();
        assert!(status.success());
        return;
    }
    assert_eq!(std::env::var_os("MURMUR_SOUND").unwrap(), wav.as_os_str());
    let folder = std::env::temp_dir().join(format!("murmur-hold-{}", std::process::id()));
    std::fs::create_dir(&folder).unwrap();
    let mut app = App::new(Places {
        settings: folder.join("settings.txt"),
        words: folder.join("words.json"),
        languages: PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("models"),
    });
    app.settings.language = "bn".into();
    if std::env::var_os("MURMUR_TEST_HYBRID").is_some() {
        app.profile.mode = crate::rules::Mode::Hybrid;
    }
    let keys = app.shortcut();
    let mut state = ModifierState::default();
    let start = Instant::now();
    app.keys(
        state.changed(&keys, CGEventFlags::MaskAlternate, 61, Duration::ZERO),
        Duration::ZERO,
    );
    let mut commits = 0;
    let mut released = false;
    let mut heard = false;
    let mut level = false;
    while start.elapsed() < Duration::from_secs(18) {
        let now = start.elapsed();
        if !released && now >= Duration::from_millis(7700) {
            released = true;
            state.changed(&keys, CGEventFlags::empty(), 61, now);
        }
        app.keys(
            state.held(&keys, now, !released && now > Duration::from_millis(170)),
            now,
        );
        let out = app.tick(now, || Ok(()));
        heard |= app.hears();
        level |= app.hearing().2 > 0.01;
        if commit(out.is_some(), app.hears(), app.ends(), false) {
            assert!(released);
            commits += 1;
        }
        if released && !app.busy() {
            break;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    assert!(heard && level);
    assert_eq!(commits, 1);
    assert!(app.last().contains("দেশের"), "{}", app.last());
    let file = folder.join("words.json");
    let saved: serde_json::Value = serde_json::from_slice(&std::fs::read(&file).unwrap()).unwrap();
    assert_eq!(saved["said"].as_array().unwrap().len(), 1);
    assert_eq!(saved["said"][0]["text"], app.last());
    std::fs::remove_file(file).unwrap();
    std::fs::remove_dir(folder).unwrap();
}
