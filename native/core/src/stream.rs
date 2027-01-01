// One recognizer per recording thread. Only model weights survive a recording.
use super::{
    gain::Gain,
    rules::{Mode, Pipeline, Profile},
};
use std::{cell::RefCell, sync::OnceLock};
use tinyasr::{Event, Files, Models, Options, Session, Word};

#[path = "../../../src/steady.rs"]
mod steady;
static CACHE: [OnceLock<Models>; 2] = [OnceLock::new(), OnceLock::new()];
struct Stream {
    decoder: Session<'static>,
    gain: Gain,
    pipe: Pipeline,
    samples: u64,
    index: u64,
    partial: String,
    stable: steady::Steady,
    written: String,
}
thread_local! {static ACTIVE:RefCell<Option<Stream>>=const { RefCell::new(None) };}

fn words(items: impl Iterator<Item = Word>) -> String {
    let mut text = String::new();
    for item in items {
        if !item.join && !text.is_empty() {
            text.push(' ')
        }
        text.push_str(&item.text);
    }
    text
}
impl Stream {
    fn take(&mut self, events: Vec<Event>) {
        for event in events {
            match event {
                Event::Partial { open, tail } => {
                    let parts = open
                        .iter()
                        .map(|w| {
                            if w.join {
                                w.text.clone()
                            } else {
                                format!(" {}", w.text)
                            }
                        })
                        .collect();
                    self.stable.open(parts);
                    self.partial = words(open.into_iter().chain(tail));
                }
                Event::Commit(list) => {
                    self.stable = steady::Steady::default();
                    self.index += 1;
                    self.partial.clear();
                    self.pipe.utterance(
                        1,
                        self.index,
                        &words(list.into_iter()),
                        self.samples / 16,
                        0,
                    );
                }
                _ => {}
            }
        }
    }
    fn update(&mut self, input: &[i16], end: bool, incremental: bool) -> String {
        let mut data: Vec<_> = input.iter().map(|&s| s as f32 / 32768.).collect();
        self.gain.process(&mut data);
        self.samples += input.len() as u64;
        if !data.is_empty() {
            let events = self.decoder.push(&data);
            self.take(events);
        }
        if end {
            let events = self.decoder.finish();
            self.take(events);
            self.pipe.expire(u64::MAX);
            self.partial.clear();
        }
        if self.pipe.canceled {
            return String::new();
        }
        if incremental {
            let mut text = self.pipe.text.clone();
            let live = self.stable.out.trim_start();
            if !end && !live.is_empty() && self.pipe.plain_partial(&self.partial) {
                if !text.is_empty()
                    && !text.ends_with(char::is_whitespace)
                    && !text.ends_with(['(', '“', '@', '#', '/', '-'])
                    && !live.starts_with([',', '.', '।', '!', '?', ')', '”'])
                {
                    text.push(' ');
                }
                text.push_str(live);
            }
            return steady::delta(&mut self.written, &text).unwrap_or_default();
        }
        let mut text = self.pipe.text.clone();
        if !self.pipe.paused && !self.pipe.stopped && !self.partial.is_empty() {
            if !text.is_empty() && !text.ends_with(char::is_whitespace) {
                text.push(' ')
            }
            text.push_str(&self.partial);
        }
        text
    }
}

/// # Safety
/// Both model buffers must remain readable for the stated lengths during this call.
/// A null model requests a cached language only. Returns 1 on cache miss.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn murmur_begin(
    model: *const u8,
    m: usize,
    vad: *const u8,
    v: usize,
    bn: i32,
) -> i32 {
    std::panic::catch_unwind(|| {
        ACTIVE.with(|s| s.replace(None));
        let Some(slot) = CACHE.get(bn as usize) else {
            return -1;
        };
        if slot.get().is_none() {
            if model.is_null() {
                return 1;
            }
            if vad.is_null() || m == 0 || v == 0 || m > 512 << 20 || v > 128 << 20 {
                return -1;
            }
            let files = unsafe {
                Files {
                    asr: std::slice::from_raw_parts(model, m),
                    vad: std::slice::from_raw_parts(vad, v),
                }
            };
            let Ok(mut weights) = Models::load(files) else {
                return -2;
            };
            weights.set_threads(2);
            let _ = slot.set(weights);
        }
        let Ok(decoder) = Session::new(
            slot.get().unwrap(),
            if bn == 1 { "bn" } else { "en" },
            Options::default(),
        ) else {
            return -2;
        };
        let pipe = Pipeline::new(Profile {
            mode: Mode::Hybrid,
            history: false,
            ..Default::default()
        });
        ACTIVE.with(|s| {
            s.replace(Some(Stream {
                decoder,
                pipe,
                gain: Gain::default(),
                samples: 0,
                index: 0,
                partial: String::new(),
                stable: steady::Steady::default(),
                written: String::new(),
            }))
        });
        0
    })
    .unwrap_or(-2)
}

#[unsafe(no_mangle)]
pub extern "C" fn murmur_cancel() {
    ACTIVE.with(|s| s.replace(None));
}

/// # Safety
/// PCM and output must be valid disjoint buffers. Invoke on the begin thread.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn murmur_feed(
    pcm: *const i16,
    n: usize,
    end: i32,
    out: *mut u8,
    cap: usize,
) -> i32 {
    if !(0..=3).contains(&end)
        || n > 16000
        || out.is_null()
        || n > 0 && (pcm.is_null() || !pcm.is_aligned())
    {
        return -1;
    }
    std::panic::catch_unwind(|| {
        ACTIVE.with(|cell| {
            let Some(mut state) = cell.take() else {
                return -1;
            };
            if state.samples + n as u64 > 120 * 16000 {
                return -1;
            }
            let samples = if n == 0 {
                &[]
            } else {
                unsafe { std::slice::from_raw_parts(pcm, n) }
            };
            let text = state.update(samples, end & 1 != 0, end & 2 != 0);
            if text.len() > cap {
                return -3;
            }
            unsafe { std::ptr::copy_nonoverlapping(text.as_ptr(), out, text.len()) }
            if end & 1 == 0 {
                cell.replace(Some(state));
            }
            text.len() as i32
        })
    })
    .unwrap_or(-2)
}
