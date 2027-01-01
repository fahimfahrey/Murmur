//! Writing where the cursor is, as if it was typed.

use objc2_app_kit::NSEvent;
use objc2_core_foundation::{CFBoolean, CFDictionary, CFString, CFType};
use objc2_core_graphics::{
    CGEvent, CGEventField, CGEventFlags, CGEventSource, CGEventSourceStateID, CGEventTapLocation,
};
use std::thread;
#[link(name = "ApplicationServices", kind = "framework")]
unsafe extern "C" {
    fn AXUIElementCreateSystemWide() -> *const CFType;
    fn AXUIElementGetPid(element: *const CFType, pid: *mut i32) -> i32;
    fn AXUIElementCreateApplication(pid: i32) -> *const CFType;
    fn AXUIElementCopyAttributeValue(
        element: *const CFType,
        key: *const CFString,
        out: *mut *const CFType,
    ) -> i32;
    fn AXUIElementIsAttributeSettable(
        element: *const CFType,
        key: *const CFString,
        flag: *mut u8,
    ) -> i32;
    fn AXUIElementSetAttributeValue(
        element: *const CFType,
        key: *const CFString,
        value: *const CFType,
    ) -> i32;
    fn AXUIElementSetMessagingTimeout(element: *const CFType, seconds: f32) -> i32;
    fn CFRelease(value: *const CFType);
    fn CFEqual(a: *const CFType, b: *const CFType) -> u8;
    fn CFGetTypeID(value: *const CFType) -> usize;
    fn AXValueGetTypeID() -> usize;
    fn AXValueGetValue(value: *const CFType, kind: i32, out: *mut Range) -> u8;
    fn AXIsProcessTrusted() -> u8;
    fn AXIsProcessTrustedWithOptions(options: *const CFDictionary<CFString, CFType>) -> u8;
}
#[link(name = "CoreGraphics", kind = "framework")]
unsafe extern "C" {
    fn CGPreflightPostEventAccess() -> u8;
    fn CGRequestPostEventAccess() -> u8;
}

pub fn allowed() -> bool {
    // SAFETY: a plain question.
    unsafe { AXIsProcessTrusted() != 0 }
}

/// macOS shows its own question, and puts Murmur in the list.
pub fn ask() {
    let ask = CFString::from_static_str("AXTrustedCheckOptionPrompt");
    let yes: &CFType = CFBoolean::new(true);
    let options = CFDictionary::from_slices(&[&*ask], &[yes]);
    // SAFETY: the options live through the call.
    unsafe { AXIsProcessTrustedWithOptions(&*options) };
}

/// On each event Murmur sends, to know it again.
const MARK: i64 = 0x426f_6c6f;

pub fn is_ours(event: &NSEvent) -> bool {
    event.CGEvent().is_some_and(|event| {
        CGEvent::integer_value_field(Some(&event), CGEventField::EventSourceUserData) == MARK
    })
}

use std::io::Write as _;
use std::sync::{
    Arc, OnceLock,
    atomic::{AtomicU64, Ordering},
};
use std::time::{Duration, Instant};

pub fn post_allowed() -> bool {
    // SAFETY: a plain question.
    unsafe { CGPreflightPostEventAccess() != 0 }
}

/// Only with `--debug-writing`: a local record of decisions, without speech text.
fn debugging() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    let on = *ON.get_or_init(|| {
        if !std::env::args().any(|arg| arg == "--debug-writing") {
            return false;
        }
        let dir = std::env::var_os("HOME")
            .map(std::path::PathBuf::from)
            .unwrap_or_default()
            .join("Library/Application Support/Murmur");
        let _ = std::fs::create_dir_all(&dir);
        let _ = std::fs::File::create(dir.join("writer.log"));
        true
    });
    on
}
pub fn debug(line: &str) {
    if !debugging() {
        return;
    }
    let file = std::env::var_os("HOME")
        .map(std::path::PathBuf::from)
        .unwrap_or_default()
        .join("Library/Application Support/Murmur/writer.log");
    if let Ok(mut file) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(file)
    {
        let _ = writeln!(file, "{line}");
    }
}
type Check<T> = Result<T, &'static str>;
const FIELD: &str = "No editable field detected. Click inside the editor and start again.";
const CHANGED: &str = "The focused app or text field changed. Dictation paused outside Murmur.";
const SELECTION: &str = "The cursor moved or text is selected. Place the cursor and try again.";
const DENIED: &str = "Allow Murmur in Privacy & Security → Accessibility.";
const SECURE: &str = "Typing is blocked in a secure field.";
const REFUSED: &str = "The editor did not confirm insertion. Check the text before copying.";
const CANCELED: &str = "Typing canceled.";
const CONTROL: &str = "This editor does not support direct multiline insertion.";
struct Owned(*const CFType);
impl Drop for Owned {
    fn drop(&mut self) {
        unsafe { CFRelease(self.0) }
    }
}
impl Owned {
    fn new(p: *const CFType) -> Option<Self> {
        if p.is_null() {
            None
        } else {
            unsafe {
                AXUIElementSetMessagingTimeout(p, 0.18);
            }
            Some(Self(p))
        }
    }
    fn attr(&self, name: &'static str) -> Option<Owned> {
        let mut value = std::ptr::null();
        let key = CFString::from_static_str(name);
        if unsafe { AXUIElementCopyAttributeValue(self.0, &*key, &mut value) } != 0
            || value.is_null()
        {
            return None;
        }
        Some(Owned(value))
    }
    fn matches(&self, name: &'static str) -> bool {
        let key = CFString::from_static_str(name);
        unsafe { CFEqual(self.0, (&*key as *const CFString).cast()) != 0 }
    }
    fn pid(&self) -> Option<i32> {
        let mut pid = 0;
        (unsafe { AXUIElementGetPid(self.0, &mut pid) } == 0 && pid > 0).then_some(pid)
    }
    fn same(&self, other: &Self) -> bool {
        unsafe { CFEqual(self.0, other.0) != 0 }
    }
    fn role_name(&self) -> &'static str {
        for name in [
            "AXTextField",
            "AXTextArea",
            "AXComboBox",
            "AXSearchField",
            "AXGroup",
            "AXWebArea",
            "AXScrollArea",
            "AXWindow",
            "AXApplication",
            "AXStaticText",
            "AXButton",
            "AXLink",
            "AXImage",
            "AXList",
            "AXRow",
            "AXHeading",
            "AXParagraph",
        ] {
            if self.matches(name) {
                return name;
            }
        }
        "other"
    }
}
#[repr(C)]
#[derive(Default, PartialEq, Clone, Copy)]
struct Range {
    location: isize,
    length: isize,
}
#[derive(Clone, Copy, PartialEq, Debug)]
enum Delivery {
    Ax,
    Unicode,
}
fn route(editable: bool, caret: Option<isize>, status: i32, writable: u8) -> Check<Delivery> {
    if !editable && caret.is_none() {
        return Err(FIELD);
    }
    if status == 0 && writable != 0 {
        return Ok(Delivery::Ax);
    }
    Ok(Delivery::Unicode)
}
fn unsupported(code: i32) -> bool {
    matches!(code, -25205 | -25206 | -25208)
}
struct Target {
    field: Owned,
    caret: Option<isize>,
    editable: bool,
    /// True once AX writes are known to do nothing here; use key events.
    keys: bool,
    multiline: bool,
}
struct Session {
    epoch: u64,
    active: Arc<AtomicU64>,
    pid: i32,
    system: Owned,
    app: Owned,
}
impl Session {
    fn check(&self) -> Check<()> {
        if self.active.load(Ordering::Acquire) != self.epoch {
            return Err(CANCELED);
        }
        if !allowed() {
            return Err(DENIED);
        }
        if super::secret() {
            return Err(SECURE);
        }
        Ok(())
    }
    fn read(&self, classify: bool) -> Check<Target> {
        self.check()?;
        let owner = self
            .system
            .attr("AXFocusedApplication")
            .and_then(|app| app.pid());
        if owner.is_some_and(|id| id != self.pid) {
            return Err(CHANGED);
        }
        // The system-wide attribute often resolves the actual child editor in web views.
        let field = if let Some(f) = self.system.attr("AXFocusedUIElement") {
            f
        } else if owner == Some(self.pid) {
            self.app.attr("AXFocusedUIElement").ok_or(FIELD)?
        } else {
            return Err(FIELD);
        };
        if field.pid() != Some(self.pid) {
            return Err(CHANGED);
        }
        unsafe {
            AXUIElementSetMessagingTimeout(field.0, 0.18);
        }
        if field
            .attr("AXSubrole")
            .is_some_and(|v| v.matches("AXSecureTextField"))
        {
            return Err(SECURE);
        }
        let role = field.attr("AXRole");
        let role_name = || role.as_ref().map_or("none", Owned::role_name);
        let named = |names: &[&'static str]| {
            role.as_ref()
                .is_some_and(|r| names.iter().any(|name| r.matches(name)))
        };
        let text_role = named(&["AXTextField", "AXTextArea", "AXComboBox", "AXSearchField"]);
        // Chromium 129 and later, including Electron, report contenteditable
        // editors (ChatGPT, Codex, comment boxes) as AXGroup. They are
        // editable text while they carry a caret.
        let group = named(&["AXGroup"]);
        let caret = if let Some(v) = field.attr("AXSelectedTextRange") {
            let mut range = Range::default();
            // SAFETY: the type ID and AXValue CFRange tag must both match.
            if unsafe {
                CFGetTypeID(v.0) != AXValueGetTypeID() || AXValueGetValue(v.0, 4, &mut range) == 0
            } {
                debug(&format!(
                    "read: bad AXSelectedTextRange (role={})",
                    role_name()
                ));
                return Err(FIELD);
            }
            if range.location < 0 || range.length != 0 {
                debug(&format!(
                    "read: selection length={} (role={})",
                    range.length,
                    role_name()
                ));
                return Err(SELECTION);
            }
            Some(range.location)
        } else {
            None
        };
        // Never fetch selected text when the range already proves it is empty.
        let empty = caret.is_some()
            || ((text_role || group)
                && field.attr("AXSelectedText").is_some_and(|v| v.matches("")));
        if !empty {
            return Err(FIELD);
        }
        let editable = text_role || group;
        // Decide once per captured editor. Web groups may have neither an ID nor classes.
        let web = classify
            && editable
            && (group
                || field.attr("AXDOMIdentifier").is_some()
                || field.attr("AXDOMClassList").is_some());
        if debugging() {
            debug(&format!(
                "read: role={} caret={caret:?} editable={editable} web={web}",
                role_name()
            ))
        }
        Ok(Target {
            field,
            caret,
            editable,
            keys: web,
            multiline: named(&["AXTextArea"]) || group,
        })
    }
    /// Ask Chromium and Electron to build their web accessibility tree.
    fn enable(&self) {
        let manual = CFString::from_static_str("AXManualAccessibility");
        let enhanced = CFString::from_static_str("AXEnhancedUserInterface");
        let yes: &CFType = CFBoolean::new(true);
        // SAFETY: the strings and value live through both calls.
        let (manual_code, enhanced_code) = unsafe {
            (
                AXUIElementSetAttributeValue(self.app.0, &*manual, yes),
                AXUIElementSetAttributeValue(self.app.0, &*enhanced, yes),
            )
        };
        // Reading the application role also wakes Chromium browsers.
        let role = self.app.attr("AXRole");
        debug(&format!(
            "enable pid={} manual={} enhanced={} app_role={}",
            self.pid,
            manual_code,
            enhanced_code,
            role.as_ref().map_or("none", Owned::role_name)
        ));
    }
    fn capture(&self) -> Check<Target> {
        // Electron and Chromium apps publish their web tree asynchronously.
        // The first build can take a few seconds on a busy browser.
        let started = Instant::now();
        let mut attempt = 0u32;
        loop {
            match self.read(true) {
                Ok(target) => {
                    debug(&format!(
                        "capture: ok after {} ms (attempt {attempt})",
                        started.elapsed().as_millis()
                    ));
                    return Ok(target);
                }
                Err(FIELD) if started.elapsed() < Duration::from_millis(4500) => {
                    if attempt == 0 || attempt % 12 == 0 {
                        self.enable();
                    }
                    attempt += 1;
                    thread::sleep(Duration::from_millis(70));
                }
                other => {
                    debug(&format!("capture: stopped with {:?}", other.as_ref().err()));
                    return other;
                }
            }
        }
    }
}
impl Target {
    fn verify(&self, s: &Session) -> Check<()> {
        // A successful insertion can precede the editor's next AX notification.
        // Browser editors can take a few hundred milliseconds to report the caret.
        for i in 0..20 {
            match s.read(false) {
                Ok(next) if !self.field.same(&next.field) => return Err(CHANGED),
                Ok(next) if self.keys || next.caret == self.caret => {
                    if self.keys && next.caret != self.caret {
                        debug(&format!(
                            "verify: same field, caret {:?} expected {:?}",
                            next.caret, self.caret
                        ));
                    }
                    return s.check();
                }
                Ok(_) if i == 19 => return Err(SELECTION),
                Err(FIELD) if i < 19 => {}
                Err(why) => return Err(why),
                _ => {}
            }
            thread::sleep(Duration::from_millis(20));
        }
        Err(FIELD)
    }
    /// Wait briefly for the caret this AX write should have moved.
    fn confirmed(&self, s: &Session) -> bool {
        for _ in 0..10 {
            match s.read(false) {
                Ok(next) if !self.field.same(&next.field) => return false,
                Ok(next) if next.caret == self.caret => return true,
                Ok(_) | Err(FIELD) => thread::sleep(Duration::from_millis(15)),
                Err(_) => return false,
            }
        }
        false
    }
    fn advance(&mut self, text: &str) {
        if let Some(pos) = &mut self.caret {
            *pos += text.encode_utf16().count() as isize
        }
    }
    fn append(&mut self, s: &Session, delta: &str) -> Check<()> {
        self.verify(s)?;
        let clean = field_text(delta, self.multiline, self.keys);
        let delta = clean.as_ref();
        if !self.keys {
            let key = CFString::from_static_str("AXSelectedText");
            let mut writable = 0;
            let status =
                unsafe { AXUIElementIsAttributeSettable(self.field.0, &*key, &mut writable) };
            let delivery = route(self.editable, self.caret, status, writable);
            debug(&format!(
                "append: editable={} caret={:?} ax_status={status} writable={writable} delivery={delivery:?}",
                self.editable, self.caret
            ));
            if delivery? == Delivery::Ax {
                let before = self.caret;
                let value = CFString::from_str(delta);
                s.check()?;
                let result = unsafe {
                    AXUIElementSetAttributeValue(
                        self.field.0,
                        &*key,
                        (&*value as *const CFString).cast(),
                    )
                };
                debug(&format!("append: AX write result={result}"));
                if result == 0 {
                    self.advance(delta);
                    if before.is_none() || self.confirmed(s) {
                        return Ok(());
                    }
                    // A slow AX notification does not prove failure. Replaying
                    // the same text here can duplicate it, even in another field.
                    // Continue with later deltas via Unicode only when the original
                    // field is still focused and there is no selection.
                    let current = s.read(false)?;
                    if !self.field.same(&current.field) {
                        return Err(CHANGED);
                    }
                    self.keys = true;
                    return Ok(());
                } else if !unsupported(result) || !self.editable {
                    return Err(REFUSED);
                }
            }
            self.keys = true;
        }
        // Web editors take plain Unicode key events as ordinary typing.
        // Chromium can drop long payloads, so send one grapheme at a time.
        use unicode_segmentation::UnicodeSegmentation;
        let safe = if delta.contains('\n') {
            field_text(delta, self.multiline, true)
        } else {
            delta.into()
        };
        let delta = safe.as_ref();
        // Posting events uses the Accessibility permission. Its own check can
        // stay false after the grant, so ask once and post anyway.
        if !post_allowed() {
            static ASKED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
            if !ASKED.swap(true, Ordering::Relaxed) {
                debug("append: asking to post events");
                unsafe { CGRequestPostEventAccess() };
            }
        }
        let source = CGEventSource::new(CGEventSourceStateID::HIDSystemState).ok_or(REFUSED)?;
        let mut buffer = [0u16; 20];
        for cluster in delta.graphemes(true) {
            let len = encode_cluster(cluster, &mut buffer)?;
            self.post(s, &source, &buffer[..len])?;
        }
        self.verify(s)
    }
    fn post(&mut self, s: &Session, source: &CGEventSource, units: &[u16]) -> Check<()> {
        // HID events follow focus. Recheck the actual field, not just the PID,
        // before each grapheme, including after a permission prompt.
        let focused = s
            .system
            .attr("AXFocusedUIElement")
            .or_else(|| {
                s.system
                    .attr("AXFocusedApplication")
                    .filter(|app| app.pid() == Some(s.pid))
                    .and_then(|_| s.app.attr("AXFocusedUIElement"))
            })
            .ok_or(FIELD)?;
        if !focused.same(&self.field) || focused.pid() != Some(s.pid) {
            return Err(CHANGED);
        }
        if focused
            .attr("AXSubrole")
            .is_some_and(|v| v.matches("AXSecureTextField"))
        {
            return Err(SECURE);
        }
        s.check()?;
        for down in [true, false] {
            let event = CGEvent::new_keyboard_event(Some(source), 0, down).ok_or(REFUSED)?;
            CGEvent::set_flags(Some(&event), CGEventFlags::empty());
            CGEvent::set_integer_value_field(Some(&event), CGEventField::EventSourceUserData, MARK);
            unsafe {
                CGEvent::keyboard_set_unicode_string(
                    Some(&event),
                    units.len() as _,
                    units.as_ptr(),
                );
            }
            CGEvent::post(CGEventTapLocation::HIDEventTap, Some(&event));
        }
        if let Some(pos) = &mut self.caret {
            *pos += units.len() as isize
        }
        thread::sleep(Duration::from_millis(3));
        Ok(())
    }
}
// Never synthesize Return or Tab. They can submit a chat or move focus.
// Native text areas accept literal breaks. Rich editors get Unicode line
// separators. A single-line field gets spaces so following words still land.
fn field_text(text: &str, multiline: bool, keys: bool) -> std::borrow::Cow<'_, str> {
    if !text.chars().any(char::is_control) {
        return text.into();
    }
    let mut output = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '\n' if multiline => output.push(if keys { '\u{2028}' } else { '\n' }),
            '\t' if multiline => output.push_str("    "),
            c if c.is_control() => output.push(' '),
            c => output.push(c),
        }
    }
    output.into()
}
fn encode_cluster(g: &str, buffer: &mut [u16; 20]) -> Check<usize> {
    let mut len = 0;
    for unit in g.encode_utf16() {
        *buffer.get_mut(len).ok_or(CONTROL)? = unit;
        len += 1;
    }
    Ok(len)
}
enum Message {
    Start(u64, i32),
    Append(u64, i32, String),
    End(u64),
}
pub struct Writer {
    tx: std::sync::mpsc::Sender<Message>,
    errors: std::sync::mpsc::Receiver<(u64, &'static str)>,
    active: Arc<AtomicU64>,
}
impl Writer {
    pub fn new() -> Self {
        // Never make the first thread wait for a slow editor.
        let (tx, rx) = std::sync::mpsc::channel();
        let (error, errors) = std::sync::mpsc::channel();
        let active = Arc::new(AtomicU64::new(0));
        let id = active.clone();
        thread::spawn(move || {
            let mut target: Option<(Session, Target)> = None;
            for msg in rx {
                let (epoch, result) = match msg {
                    Message::Start(epoch, pid) => {
                        target = None;
                        debug(&format!("start epoch={epoch} pid={pid}"));
                        let result = (|| {
                            if !allowed() {
                                return Err(DENIED);
                            }
                            let system = Owned::new(unsafe { AXUIElementCreateSystemWide() })
                                .ok_or(FIELD)?;
                            let app = Owned::new(unsafe { AXUIElementCreateApplication(pid) })
                                .ok_or(FIELD)?;
                            let s = Session {
                                epoch,
                                pid,
                                active: id.clone(),
                                app,
                                system,
                            };
                            let field = s.capture()?;
                            target = Some((s, field));
                            Ok(())
                        })();
                        (epoch, result)
                    }
                    Message::Append(epoch, pid, text) => {
                        let Some((s, field)) = target.as_mut() else {
                            continue;
                        };
                        if epoch != s.epoch || s.pid != pid {
                            continue;
                        }
                        (epoch, field.append(s, &text))
                    }
                    Message::End(epoch) => {
                        if target.as_ref().is_some_and(|(s, _)| s.epoch == epoch) {
                            target = None
                        }
                        continue;
                    }
                };
                if let Err(reason) = result {
                    debug(&format!("epoch={epoch} failed: {reason}"));
                    target = None;
                    if reason != CANCELED {
                        let _ = error.send((epoch, reason));
                    }
                }
            }
        });
        Self { tx, errors, active }
    }
    fn epoch(&self) -> u64 {
        self.active.load(Ordering::Acquire)
    }
    pub fn start(&self, pid: i32) {
        let epoch = self.active.fetch_add(1, Ordering::AcqRel) + 1;
        let _ = self.tx.send(Message::Start(epoch, pid));
    }
    pub fn stop(&self) {
        let epoch = self.active.fetch_add(1, Ordering::AcqRel);
        let _ = self.tx.send(Message::End(epoch));
    }
    pub fn finish(&self) {
        let _ = self.tx.send(Message::End(self.epoch()));
    }
    pub fn failure(&self) -> Option<&'static str> {
        self.errors
            .try_iter()
            .find(|(epoch, _)| *epoch == self.epoch())
            .map(|(_, why)| why)
    }
    pub fn write(&self, pid: i32, s: String) {
        let _ = self.tx.send(Message::Append(self.epoch(), pid, s));
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn layout_commands_never_post_control_keys_or_drop_following_words() {
        let sample = "a\nb\n\nc\td";
        assert_eq!(field_text(sample, true, false), "a\nb\n\nc    d");
        assert_eq!(
            field_text(sample, true, true),
            "a\u{2028}b\u{2028}\u{2028}c    d"
        );
        assert_eq!(field_text(sample, false, true), "a b  c d");
        assert_eq!(field_text(sample, false, false), "a b  c d");
    }
    #[test]
    fn stream_read_only_editors() {
        assert_eq!(route(true, Some(0), 0, 0), Ok(Delivery::Unicode));
        assert_eq!(route(true, None, -25205, 0), Ok(Delivery::Unicode));
        assert_eq!(route(true, Some(3), 0, 1), Ok(Delivery::Ax));
        assert_eq!(route(false, Some(0), 0, 0), Ok(Delivery::Unicode));
        assert_eq!(route(true, Some(3), -25204, 0), Ok(Delivery::Unicode));
        assert!(route(false, None, 0, 0).is_err());
        assert!(route(false, None, 0, 1).is_err());
    }
    #[test]
    fn grapheme_encoding_is_lossless() {
        let mut buffer = [0u16; 20];
        for g in ["ক্ষি", "👩🏽‍💻", "a", "e\u{301}"] {
            let n = encode_cluster(g, &mut buffer).unwrap();
            assert_eq!(String::from_utf16(&buffer[..n]).unwrap(), g);
        }
        assert_eq!(encode_cluster(&"a".repeat(21), &mut buffer), Err(CONTROL));
    }
    #[test]
    fn never_replay_uncertain_writes() {
        assert!(unsupported(-25205));
        assert!(!unsupported(-25204));
        assert!(!unsupported(0));
    }
}
