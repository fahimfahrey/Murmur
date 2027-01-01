//! Writing where the cursor is, as if it was typed.

use std::{
    sync::{
        Mutex, OnceLock,
        atomic::{AtomicU64, Ordering},
        mpsc::{Sender, SyncSender, channel, sync_channel},
    },
    thread,
    time::Duration,
};

use windows::Win32::{
    System::Com::{CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx},
    UI::Accessibility::{CUIAutomation, IUIAutomation},
};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYEVENTF_EXTENDEDKEY, KEYEVENTF_KEYUP,
    KEYEVENTF_UNICODE, SendInput, VK_LCONTROL, VK_LMENU, VK_LSHIFT, VK_RSHIFT,
};

fn event(key: u16, unit: u16, flags: u32) -> INPUT {
    INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: key,
                wScan: unit,
                dwFlags: flags,
                time: 0,
                dwExtraInfo: 0,
            },
        },
    }
}

fn send(events: &[INPUT]) {
    // SAFETY: the list and its size are right.
    unsafe {
        SendInput(
            events.len() as u32,
            events.as_ptr(),
            size_of::<INPUT>() as i32,
        )
    };
}

/// These keys count as let go, whatever the hand does. First a key that no
/// program knows: else Windows opens Start for its own key.
pub fn let_go(held: &[u16]) {
    const NOTHING: u16 = 0xE8;
    let mut events = vec![event(NOTHING, 0, 0), event(NOTHING, 0, KEYEVENTF_KEYUP)];
    for key in held {
        // Those on the right side are extended keys, and both Windows keys.
        let more = if matches!(*key, VK_LCONTROL | VK_LMENU | VK_LSHIFT | VK_RSHIFT) {
            0
        } else {
            KEYEVENTF_EXTENDEDKEY
        };
        events.push(event(*key, 0, KEYEVENTF_KEYUP | more));
    }
    send(&events);
}

/// Writes in the right order, on a thread of its own.
static GENERATION: AtomicU64 = AtomicU64::new(0);
pub fn invalidate() {
    GENERATION.fetch_add(1, Ordering::AcqRel);
}
pub struct Writer(Sender<(u64, isize, String)>);

impl Writer {
    pub fn new() -> Self {
        let (out, words) = channel::<(u64, isize, String)>();
        thread::spawn(move || {
            for (generation, target, words) in words {
                for (index, letter) in words.chars().enumerate() {
                    if generation != GENERATION.load(Ordering::Acquire)
                        || super::front() != target
                        || (index % 8 == 0 && blocked(false))
                        || generation != GENERATION.load(Ordering::Acquire)
                    {
                        break;
                    }
                    // Never synthesize Enter, Tab or shortcuts from speech.
                    // Unicode separators preserve layout in supporting editors.
                    match letter {
                        '\n' => key('\u{2028}'),
                        c if c.is_control() => key(' '),
                        c => key(c),
                    }
                    // Some apps lose letters that come all at once.
                    thread::sleep(Duration::from_millis(1));
                }
            }
        });
        Self(out)
    }

    pub fn write(&self, target: isize, words: String) {
        let _ = self
            .0
            .send((GENERATION.load(Ordering::Acquire), target, words));
    }
}

fn key(letter: char) {
    let mut units = [0; 2];
    let events: Vec<INPUT> = letter
        .encode_utf16(&mut units)
        .iter()
        .flat_map(|unit| {
            [KEYEVENTF_UNICODE, KEYEVENTF_UNICODE | KEYEVENTF_KEYUP]
                .map(|flags| event(0, *unit, flags))
        })
        .collect();
    send(&events);
}

/// One long-lived questioner: COM is made ready once, not for every word.
type Question = (bool, SyncSender<bool>);
fn checker() -> Sender<Question> {
    let (ask, told) = channel::<Question>();
    thread::spawn(move || {
        // SAFETY: plain calls; COM is made ready on this thread first.
        let automation = unsafe {
            let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
            CoCreateInstance::<_, IUIAutomation>(&CUIAutomation, None, CLSCTX_INPROC_SERVER).ok()
        };
        let Some(automation) = automation else {
            for (_, reply) in told {
                let _ = reply.send(true);
            }
            return;
        };
        let mut pinned = None;
        for (capture, reply) in told {
            if capture {
                pinned = None;
            }
            // The COM elements never leave their owning thread. A new worker
            // after timeout may not authorize a different field mid-session.
            let allowed = unsafe {
                automation.GetFocusedElement().is_ok_and(|field| {
                    if !field.CurrentIsPassword().is_ok_and(|v| !v.as_bool()) {
                        return false;
                    }
                    if capture {
                        pinned = Some(field);
                        true
                    } else {
                        pinned.as_ref().is_some_and(|old| {
                            automation
                                .CompareElements(old, &field)
                                .is_ok_and(|v| v.as_bool())
                        })
                    }
                })
            };
            if !allowed {
                pinned = None;
            }
            let _ = reply.send(!allowed);
        }
    });
    ask
}

/// Whether a password field has the keyboard. An app that does not answer
/// soon blocks injection; a stuck questioner is replaced on the next call.
pub fn blocked(capture: bool) -> bool {
    if capture {
        invalidate();
    }
    static CHECK: OnceLock<Mutex<Option<Sender<Question>>>> = OnceLock::new();
    let mut guard = CHECK
        .get_or_init(|| Mutex::new(None))
        .lock()
        .unwrap_or_else(|e| e.into_inner());
    if guard.is_none() {
        *guard = Some(checker());
    }
    let Some(ask) = guard.as_ref() else {
        return true;
    };
    let (reply, answer) = sync_channel(1);
    if ask.send((capture, reply)).is_err() {
        *guard = Some(checker());
        return true;
    }
    match answer.recv_timeout(Duration::from_millis(250)) {
        Ok(secret) => secret,
        Err(_) => {
            *guard = None;
            true
        }
    }
}
