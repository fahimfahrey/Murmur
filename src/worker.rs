//! Hears and writes down, on a thread of its own. The language is read when
//! the user first speaks and leaves the memory after some minutes of quiet.

use std::{
    sync::{
        Arc, Mutex, MutexGuard,
        mpsc::{Receiver, RecvTimeoutError, Sender, TryRecvError, channel},
    },
    thread,
    time::{Duration, Instant},
};

use crate::{
    engine::Voice, languages::Language, mic, mixed::Mixed, shelf::Shelf, sixteen::Sixteen,
};

/// The language leaves the memory after this long with no speaking.
const IDLE: Duration = Duration::from_secs(300);
/// The end of the last word often comes after the key was let go.
const TAIL: Duration = Duration::from_millis(250);
/// A microphone that gives nothing for this long is not there.
const DEAF: Duration = Duration::from_secs(3);
const LONGEST: Duration = Duration::from_secs(600);
const TURN: Duration = Duration::from_millis(30);

pub enum Job {
    /// Open this microphone and hear these languages. `look`: find out which
    /// of them it is.
    Begin {
        profile: Box<crate::rules::Profile>,
        number: u64,
        microphone: String,
        languages: Vec<&'static Language>,
        look: bool,
    },
    End,
    Cancel,
    /// Write down what waited for its language to come.
    Waited {
        number: u64,
        languages: Vec<&'static Language>,
    },
}

#[derive(Clone, Debug, PartialEq)]
pub struct Said {
    pub words: String,
    /// Its code, or more than one: `en+bn`.
    pub language: String,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Done {
    Controlled(String),
    Said(Said),
    Nothing,
    /// The sound waits until this language is here.
    Missing(&'static Language),
    Failed(String),
}

/// What of one time of speaking is known.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Heard {
    /// Which time it is.
    pub number: u64,
    /// All the words, the newest may still change.
    pub words: String,
    /// Those that can be written into other programs. It only grows.
    pub steady: String,
    /// How loud it is now, 0 to 1.
    pub level: f32,
    pub done: Option<Done>,
}

#[derive(Clone, Default)]
pub struct Now(Arc<Mutex<Heard>>, Arc<Mutex<Vec<crate::rules::Action>>>);

impl Now {
    fn lock(&self) -> MutexGuard<'_, Heard> {
        self.0.lock().unwrap_or_else(|e| e.into_inner())
    }

    pub fn get(&self) -> Heard {
        self.lock().clone()
    }

    #[cfg(test)]
    pub fn set(&self, heard: Heard) {
        *self.lock() = heard;
    }

    pub fn actions(&self) -> Vec<crate::rules::Action> {
        std::mem::take(&mut *self.1.lock().unwrap_or_else(|e| e.into_inner()))
    }
    fn begin(&self, number: u64) {
        self.actions();
        *self.lock() = Heard {
            number,
            ..Heard::default()
        };
    }

    fn done(&self, done: Result<Done, String>) {
        let mut heard = self.lock();
        heard.level = 0.0;
        heard.done = Some(done.unwrap_or_else(Done::Failed));
    }
}

pub fn start(shelf: Shelf) -> (Sender<Job>, Now) {
    let (jobs, todo) = channel();
    let now = Now::default();
    let ours = now.clone();
    thread::spawn(move || run(Voice::new(shelf), &todo, &ours));
    (jobs, now)
}

fn run(mut voice: Voice, todo: &Receiver<Job>, now: &Now) {
    // Sound of a language that is not here yet.
    let mut waits = Vec::new();
    let mut idle = IDLE;
    loop {
        match todo.recv_timeout(idle) {
            Err(RecvTimeoutError::Timeout) => voice.keep(&[]),
            Err(RecvTimeoutError::Disconnected) => return,
            Ok(Job::Begin {
                profile,
                number,
                microphone,
                languages,
                look,
            }) => {
                idle = Duration::from_secs(profile.idle_seconds.max(1));
                now.begin(number);
                waits.clear();
                voice.keep(&languages);
                let mut ear = match Ear::new(&microphone, todo, now) {
                    Ok(ear) => ear,
                    Err(why) => {
                        now.done(Err(why));
                        continue;
                    }
                };
                now.done(hear(
                    &voice, &mut ear, &languages, look, now, &mut waits, *profile,
                ));
            }
            Ok(Job::Waited { number, languages }) => {
                now.begin(number);
                voice.keep(&languages);
                now.done(written(&voice, &waits, &languages));
            }
            Ok(Job::End | Job::Cancel) => {}
        }
    }
}

/// The words of a sound that ended.
pub fn written(
    voice: &Voice,
    sound: &[f32],
    languages: &[&'static Language],
) -> Result<Done, String> {
    if let [one] = languages {
        return Ok(said(voice.whole(one, sound)?, one.code.into()));
    }
    let mut mixed = Mixed::new(voice, languages, true)?.no_other();
    mixed.hear(sound)?;
    mixed.end()?;
    Ok(said(mixed.words(), mixed.languages()))
}

fn said(words: String, language: String) -> Done {
    if words.is_empty() {
        Done::Nothing
    } else {
        Done::Said(Said { words, language })
    }
}

enum Piece {
    Sound(Vec<f32>),
    /// The last piece.
    End(Vec<f32>),
    Cancel,
}

/// The open microphone, until the user is done.
struct Ear<'a> {
    open: Option<mic::Open>,
    sixteen: Sixteen,
    todo: &'a Receiver<Job>,
    now: &'a Now,
    start: Instant,
    last: Instant,
    ends: Option<Instant>,
    any: bool,
    gain: Gain,
    device: String,
    retried: bool,
}

impl<'a> Ear<'a> {
    fn new(microphone: &str, todo: &'a Receiver<Job>, now: &'a Now) -> Result<Self, String> {
        let open = mic::open(microphone)?;
        Ok(Self {
            sixteen: Sixteen::new(open.rate),
            open: Some(open),
            todo,
            now,
            start: Instant::now(),
            last: Instant::now(),
            ends: None,
            any: false,
            gain: Gain::default(),
            device: microphone.into(),
            retried: false,
        })
    }

    fn next(&mut self) -> Result<Piece, String> {
        loop {
            match self.todo.try_recv() {
                Ok(Job::End) => self.ends = Some(Instant::now() + TAIL),
                Ok(Job::Cancel) | Err(TryRecvError::Disconnected) => return Ok(Piece::Cancel),
                _ => {}
            }
            if self.start.elapsed() > LONGEST && self.ends.is_none() {
                self.ends = Some(Instant::now());
            }
            let Some(open) = &self.open else {
                return Ok(Piece::End(Vec::new()));
            };
            let failure = open.failed.load(std::sync::atomic::Ordering::Relaxed);
            if failure == mic::FULL {
                return Err(
                    "Audio processing fell five seconds behind. Close busy apps and retry.".into(),
                );
            }
            if failure == mic::LOST
                || (!self.any
                    && self.last.elapsed() > Duration::from_millis(1500)
                    && self.ends.is_none())
            {
                if self.retried {
                    return Err(
                        "No input from this microphone. Choose another input in Setup.".into(),
                    );
                }
                self.retried = true;
                self.open.take();
                thread::sleep(Duration::from_millis(100));
                let new = mic::open(&self.device)?;
                self.sixteen = Sixteen::new(new.rate);
                self.last = Instant::now();
                self.open = Some(new);
                continue;
            }
            let mut end = false;
            let mut sound = Vec::new();
            match open.sound.recv_timeout(TURN) {
                Ok(first) => {
                    // What waited comes in one go.
                    sound = first;
                    self.last = Instant::now();
                }
                // Its end, as when it is pulled out: keep what was said.
                Err(RecvTimeoutError::Disconnected) => end = true,
                Err(RecvTimeoutError::Timeout) => end = self.last.elapsed() > DEAF,
            }
            sound.extend(open.sound.try_iter().take(95).flatten());
            end |= self.ends.is_some_and(|end| Instant::now() >= end);
            if sound.is_empty() && !end {
                continue;
            }
            self.any |= sound.iter().any(|one| *one != 0.0);
            let mut sound = self.sixteen.take(&sound);
            self.gain.process(&mut sound);
            self.now.lock().level = loud(&sound);
            if end {
                // The microphone closes now, not when the words are ready.
                self.open = None;
                return Ok(Piece::End(sound));
            }
            return Ok(Piece::Sound(sound));
        }
    }

    /// Whether there was only nothing: macOS and Windows give that when the
    /// microphone is not allowed.
    fn deaf(&self) -> bool {
        !self.any && self.start.elapsed() > Duration::from_millis(700)
    }
}

/// From the open microphone to the last word. What is said while the
/// language is read waits.
fn hear(
    voice: &Voice,
    ear: &mut Ear,
    languages: &[&'static Language],
    look: bool,
    now: &Now,
    waits: &mut Vec<f32>,
    profile: crate::rules::Profile,
) -> Result<Done, String> {
    use crate::rules::{Mode, Pipeline, Style};
    let managed = profile.mode != Mode::Dictation || profile.style != Style::Raw;
    let mut pipeline = Pipeline::new(profile);
    let mut index = 0;
    let mut samples = 0u64;
    let mut silence = 0;
    let mut pause = 0;
    let mut mixed = Mixed::new(voice, languages, look)?;
    let mut last_partial = String::new();
    let mut last_live = String::new();
    let mut consume = |mixed: &mut Mixed, p: &mut Pipeline, ms: u64, gap: &mut u64| {
        let before = (index, p.pending());
        for chunk in mixed.drain() {
            index += 1;
            p.utterance(1, index, &chunk, ms, std::mem::take(gap));
        }
        p.expire(ms);
        before != (index, p.pending())
    };
    let mut end = false;
    while !end {
        let sound = match ear.next()? {
            Piece::Cancel => return Ok(Done::Nothing),
            Piece::Sound(sound) => sound,
            Piece::End(sound) => {
                end = true;
                sound
            }
        };
        mixed.hear(&sound)?;
        if managed {
            samples += sound.len() as u64;
            if loud(&sound) < 0.12 {
                silence += sound.len() as u64
            } else if silence > 3200 {
                pause = silence / 16;
                silence = 0
            } else {
                silence = 0
            }
            let changed = consume(&mut mixed, &mut pipeline, samples / 16, &mut pause);
            // Audio frames arrive much faster than recognition changes.
            if !changed && last_partial == mixed.partial() && last_live == mixed.live() {
                continue;
            }
            mixed.partial().clone_into(&mut last_partial);
            mixed.live().clone_into(&mut last_live);
            let live = if pipeline.plain_partial(mixed.partial()) {
                mixed.live()
            } else {
                ""
            };
            let steady = streamed(&pipeline.text, live);
            let words = format!(
                "{} {} {}",
                pipeline.text,
                if pipeline.pending() {
                    "Command…"
                } else {
                    &pipeline.feedback
                },
                if pipeline.paused { "" } else { mixed.partial() }
            );
            let mut h = now.lock();
            h.steady = steady;
            h.words = words;
            end |= pipeline.stopped;
        } else {
            mixed.drain();
            show(now, &mixed);
        }
    }
    if ear.deaf() {
        return Err(crate::system::NO_SOUND.into());
    }
    if let Some(one) = mixed.end()? {
        if managed {
            return Err("Select an installed language for commands.".into());
        }
        *waits = mixed.sound();
        return Ok(Done::Missing(one));
    }
    if managed {
        consume(&mut mixed, &mut pipeline, samples / 16, &mut pause);
        pipeline.expire(u64::MAX);
        if pipeline.canceled {
            return Ok(Done::Controlled("Canceled".into()));
        }
        if !pipeline.actions.is_empty() {
            *now.1.lock().unwrap_or_else(|e| e.into_inner()) = pipeline.actions;
        }
        if pipeline.text.is_empty() && !pipeline.feedback.is_empty() {
            return Ok(Done::Controlled(pipeline.feedback));
        }
        let mut h = now.lock();
        h.words = pipeline.text.clone();
        h.steady = pipeline.text.clone();
        return Ok(said(pipeline.text, mixed.languages()));
    }
    show(now, &mixed);
    Ok(said(mixed.words(), mixed.languages()))
}

fn show(now: &Now, mixed: &Mixed) {
    let (words, steady) = (mixed.words(), mixed.steady());
    let mut heard = now.lock();
    heard.words = words;
    heard.steady = steady;
}

/// Finished words, then the safe words of the open sentence, spaced as the
/// finished text will be.
fn streamed(base: &str, live: &str) -> String {
    let live = live.trim_start();
    if base.is_empty() {
        return live.to_owned();
    }
    if live.is_empty() {
        return base.to_owned();
    }
    let mut text = base.to_owned();
    if !base.ends_with(char::is_whitespace)
        && !base.ends_with(['(', '“', '@', '#', '/', '-'])
        && !live.starts_with([',', '.', '।', '!', '?', ')', '”'])
    {
        text.push(' ');
    }
    text.push_str(live);
    text
}

pub(crate) use crate::gain::Gain;
#[test]
fn quiet_gain_bounds() {
    let mut g = Gain::default();
    let mut silence = [0.0; 320];
    g.process(&mut silence);
    assert_eq!(silence, [0.0; 320]);
    let mut low = [0.001; 3200];
    g.process(&mut low);
    assert!(low[3199] > 0.012);
    let mut peak = [-1.0; 320];
    g.process(&mut peak);
    assert!(peak.iter().all(|x| x.abs() <= 1.0));
}

fn loud(sound: &[f32]) -> f32 {
    let power = sound.iter().map(|one| one * one).sum::<f32>() / sound.len().max(1) as f32;
    let decibel = 10.0 * power.max(1e-9).log10();
    ((decibel + 55.0) / 40.0).clamp(0.0, 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn live_words_follow_the_finished_text() {
        assert_eq!(streamed("", "I want"), "I want");
        assert_eq!(streamed("Hello.", " I want"), "Hello. I want");
        assert_eq!(streamed("Hello.", ", yes"), "Hello., yes");
        assert_eq!(streamed("Hello ", "I want"), "Hello I want");
        let hybrid = crate::rules::Profile {
            mode: crate::rules::Mode::Hybrid,
            ..Default::default()
        };
        let mut plain = crate::rules::Pipeline::new(hybrid.clone());
        assert!(plain.plain_partial("I want a cat"));
        plain.paused = true;
        assert!(!plain.plain_partial("private words"));
        plain.paused = false;
        plain.stopped = true;
        assert!(!plain.plain_partial("after stop"));
        plain.stopped = false;
        plain.canceled = true;
        assert!(!plain.plain_partial("after cancel"));
        let mut command = crate::rules::Pipeline::new(hybrid.clone());
        command.utterance(1, 1, "command", 0, 0);
        assert!(!command.plain_partial("new line"));
        let other = crate::rules::Pipeline::new(crate::rules::Profile {
            style: crate::rules::Style::Smart,
            ..hybrid
        });
        assert!(!other.plain_partial("I want a cat"));
    }

    #[test]
    fn loud_goes_from_nothing_to_one() {
        assert_eq!(loud(&[]), 0.0);
        assert_eq!(loud(&[0.0; 100]), 0.0);
        let quiet = loud(&[0.01; 100]);
        assert!(quiet > 0.2 && quiet < 0.6, "{quiet}");
        assert_eq!(loud(&[1.0; 100]), 1.0);
    }
}
