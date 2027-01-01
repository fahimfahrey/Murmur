//! Rules consume complete TinyASR utterances only. No transcript is executable.
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use unicode_normalization::UnicodeNormalization;
use unicode_segmentation::UnicodeSegmentation;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum Mode {
    #[default]
    Dictation,
    Hybrid,
    Command,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum Style {
    #[default]
    Raw,
    Smart,
    Developer,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Custom {
    pub name: String,
    pub aliases: Vec<String>,
    pub action: String,
    pub value: String,
    pub enabled: bool,
    pub confirm: bool,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct Profile {
    pub mode: Mode,
    pub style: Style,
    pub prefixes: Vec<String>,
    pub direct: bool,
    pub history: bool,
    pub overlay: bool,
    pub fallback: bool,
    pub timeout_ms: u64,
    pub digits: String,
    pub paragraph_ms: u64,
    pub idle_seconds: u64,
    pub punctuation: bool,
    pub capitalize: bool,
    pub fillers: Vec<String>,
    pub dictionary: Vec<[String; 2]>,
    pub commands: Vec<Custom>,
}
impl Default for Profile {
    fn default() -> Self {
        Self {
            mode: Mode::Dictation,
            style: Style::Raw,
            prefixes: vec!["command".into(), "কমান্ড".into()],
            direct: false,
            history: true,
            overlay: true,
            fallback: true,
            timeout_ms: 2400,
            digits: "keep".into(),
            paragraph_ms: 0,
            idle_seconds: 300,
            punctuation: false,
            capitalize: false,
            fillers: vec![],
            dictionary: vec![],
            commands: vec![],
        }
    }
}
const TECH: &[(&str, &str)] = &[
    ("নেক্সট জেএস", "Next.js"),
    ("নোড জেএস", "Node.js"),
    ("টাইপস্ক্রিপ্ট", "TypeScript"),
    ("জাভাস্ক্রিপ্ট", "JavaScript"),
    ("রিয়েক্ট", "React"),
    ("গিটহাব", "GitHub"),
    ("কোডেক্স", "Codex"),
    ("ডকার", "Docker"),
    ("পোস্টগ্রেস", "Postgres"),
    ("টেলিগ্রাম", "Telegram"),
    ("এপিআই", "API"),
    ("type script", "TypeScript"),
    ("java script", "JavaScript"),
    ("git hub", "GitHub"),
    ("next js", "Next.js"),
    ("node js", "Node.js"),
];
pub const BUILTINS: &[(&str, &str)] = &[
    ("newline", "new line|next line|newline|নতুন লাইন|পরের লাইন"),
    ("paragraph", "new paragraph|নতুন প্যারাগ্রাফ"),
    ("space", "space|স্পেস"),
    ("tab", "tab|ট্যাব"),
    ("backspace", "backspace|ব্যাকস্পেস"),
    ("word", "delete last word|শেষ শব্দ মুছে দাও"),
    ("sentence", "delete last sentence|শেষ বাক্য মুছে দাও"),
    ("undo", "undo|আনডু করো"),
    ("redo", "redo|রিডু করো"),
    ("copy", "copy|কপি করো"),
    ("confirm", "confirm|নিশ্চিত করো"),
    ("clear", "clear dictated text|বলা লেখা মুছে দাও"),
    ("comma", "comma|কমা"),
    ("period", "full stop|period|ফুলস্টপ"),
    ("dari", "দাঁড়ি|দাঁড়ি|dari"),
    ("question", "question mark|প্রশ্নবোধক চিহ্ন"),
    ("exclaim", "exclamation mark|বিস্ময়বোধক চিহ্ন"),
    ("colon", "colon|কোলন"),
    ("semicolon", "semicolon|সেমিকোলন"),
    ("left", "open bracket|ব্র্যাকেট শুরু"),
    ("right", "close bracket|ব্র্যাকেট শেষ"),
    ("quote", "open quote|উদ্ধৃতি শুরু"),
    ("endquote", "close quote|উদ্ধৃতি শেষ"),
    ("at", "at sign|অ্যাট সাইন"),
    ("hash", "hash|হ্যাশ"),
    ("slash", "slash|স্ল্যাশ"),
    ("hyphen", "hyphen|হাইফেন"),
    ("pause", "pause dictation|লেখা থামাও"),
    (
        "resume",
        "resume dictation|start recording|আবার লেখো|আবার লিখো",
    ),
    ("stop", "stop recording|রেকর্ডিং বন্ধ করো"),
    ("cancel", "cancel dictation|বাতিল করো"),
    ("smart", "smart mode|স্মার্ট মোড"),
    ("raw", "raw mode|র মোড"),
    ("developer", "developer mode|ডেভেলপার মোড"),
    ("hybrid", "hybrid mode|হাইব্রিড মোড"),
    ("command", "command mode|কমান্ড মোড"),
    ("dictation", "dictation mode|ডিকটেশন মোড"),
    ("en", "english mode|ইংরেজি মোড"),
    ("bn", "bengali mode|বাংলা মোড"),
    ("louder", "volume up|ভলিউম বাড়াও"),
    ("softer", "volume down|ভলিউম কমাও"),
    ("mute", "mute|মিউট করো"),
    ("unmute", "unmute|আনমিউট করো"),
    ("browser", "launch browser|open browser|ব্রাউজার খোলো"),
    ("calculator", "open calculator|ক্যালকুলেটর খোলো"),
    ("settings", "open settings|সেটিংস খোলো"),
    ("files", "open file manager|ফাইল ম্যানেজার খোলো"),
];
fn literal(id: &str) -> Option<&'static str> {
    Some(match id {
        "newline" => "\n",
        "paragraph" => "\n\n",
        "space" => " ",
        "tab" => "\t",
        "comma" => ",",
        "period" => ".",
        "dari" => "।",
        "question" => "?",
        "exclaim" => "!",
        "colon" => ":",
        "semicolon" => ";",
        "left" => "(",
        "right" => ")",
        "quote" => "“",
        "endquote" => "”",
        "at" => "@",
        "hash" => "#",
        "slash" => "/",
        "hyphen" => "-",
        _ => return None,
    })
}
fn normalized(s: &str) -> String {
    let mut out = String::new();
    let mut blank = false;
    for c in s.nfc().flat_map(char::to_lowercase) {
        if c.is_whitespace() || c.is_ascii_punctuation() || "।…“”‘’–—".contains(c) {
            blank = true;
        } else {
            if blank && !out.is_empty() {
                out.push(' ')
            }
            blank = false;
            out.push(c)
        }
    }
    out
}
pub fn valid_url(s: &str) -> bool {
    let Some(body) = s.strip_prefix("https://") else {
        return false;
    };
    let host = body.split('/').next().unwrap_or("");
    host.contains('.')
        && host.len() <= 253
        && host.split('.').all(|x| {
            !x.is_empty()
                && x.len() <= 63
                && !x.starts_with('-')
                && !x.ends_with('-')
                && x.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
        })
        && s.len() <= 2048
        && s.bytes()
            .all(|b| b.is_ascii_graphic() && !b"\\\"<>\x60".contains(&b))
}
impl Profile {
    pub fn validate(&self) -> Result<(), String> {
        if self.prefixes.is_empty()
            || self.prefixes.len() > 8
            || self.commands.len() > 128
            || self.dictionary.len() > 512
            || self.fillers.len() > 128
            || !(400..=10000).contains(&self.timeout_ms)
            || !(30..=3600).contains(&self.idle_seconds)
            || !(self.paragraph_ms == 0 || (1000..=10000).contains(&self.paragraph_ms))
            || !matches!(self.digits.as_str(), "keep" | "en" | "bn")
        {
            return Err("Check timing, number format or rule count.".into());
        }
        let mut names = HashSet::new();
        let mut aliases = HashSet::new();
        for (_, list) in BUILTINS {
            for a in list.split('|') {
                aliases.insert(normalized(a));
            }
        }
        let clean = |s: &str| {
            !normalized(s).is_empty() && s.len() <= 256 && !s.chars().any(char::is_control)
        };
        for p in &self.prefixes {
            if !clean(p) || !names.insert(normalized(p)) {
                return Err("Empty or duplicate command prefix.".into());
            }
        }
        names.clear();
        for [key, val] in &self.dictionary {
            if !clean(key)
                || !names.insert(normalized(key))
                || val.len() > 512
                || val.chars().any(char::is_control)
            {
                return Err("Invalid or repeated dictionary phrase.".into());
            }
        }
        for f in &self.fillers {
            if !clean(f) || !names.insert(normalized(f)) {
                return Err("Invalid or conflicting filler.".into());
            }
        }
        names.clear();
        for c in &self.commands {
            if !clean(&c.name)
                || !names.insert(normalized(&c.name))
                || c.aliases.is_empty()
                || c.aliases.len() > 16
            {
                return Err("Each command needs a unique name and 1–16 phrases.".into());
            }
            for a in &c.aliases {
                if !clean(a) || !aliases.insert(normalized(a)) {
                    return Err(format!("Invalid or duplicate command alias: {a}"));
                }
            }
            let ok = match c.action.as_str() {
                "text" => {
                    !c.value.is_empty()
                        && c.value.len() <= 4096
                        && !c
                            .value
                            .chars()
                            .any(|v| v.is_control() && !matches!(v, '\n' | '\t'))
                }
                "url" => valid_url(&c.value),
                "builtin" => BUILTINS.iter().any(|(key, _)| key == &c.value),
                "app" => {
                    c.value.len() < 160
                        && c.value.contains('.')
                        && c.value.split('.').all(|s| {
                            !s.is_empty()
                                && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
                        })
                }
                _ => false,
            };
            if !ok {
                return Err(format!(
                    "Unsupported action or invalid value for {}",
                    c.name
                ));
            }
        }
        if serde_json::to_vec(self).map_or(true, |v| v.len() > 131072) {
            return Err("Voice settings exceed 128 KiB.".into());
        }
        Ok(())
    }
    pub fn load(path: &std::path::Path) -> Result<Self, String> {
        if !path.exists() {
            return Ok(Self::default());
        }
        if path.metadata().map_err(|e| e.to_string())?.len() > 131072 {
            return Err("File too large".into());
        }
        let p: Self = serde_json::from_slice(&std::fs::read(path).map_err(|e| e.to_string())?)
            .map_err(|e| e.to_string())?;
        p.validate()?;
        Ok(p)
    }
    pub fn save(&self, path: &std::path::Path) -> Result<(), String> {
        self.validate()?;
        let folder = path.parent().ok_or("Invalid settings path")?;
        std::fs::create_dir_all(folder).map_err(|e| e.to_string())?;
        let temp = path.with_extension("new");
        let mut opts = std::fs::OpenOptions::new();
        opts.write(true).create(true).truncate(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            opts.mode(0o600);
        }
        let f = opts.open(&temp).map_err(|e| e.to_string())?;
        serde_json::to_writer(f, self).map_err(|e| e.to_string())?;
        std::fs::rename(temp, path).map_err(|e| e.to_string())
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Action {
    pub id: String,
    pub value: String,
    pub confirm: bool,
}
#[derive(Default)]
pub struct Pipeline {
    pub cfg: Profile,
    pub text: String,
    pub actions: Vec<Action>,
    pub feedback: String,
    pub paused: bool,
    pub stopped: bool,
    pub canceled: bool,
    last_id: (u64, u64),
    undo: Vec<String>,
    redo: Vec<String>,
    builtins: HashMap<String, String>,
    prefixes: Vec<String>,
    replacements: Vec<(Vec<String>, String)>,
    confirmation: Option<(Action, u64)>,
    pending: Option<(String, u64)>,
}
impl Pipeline {
    pub fn new(cfg: Profile) -> Self {
        let mut builtins = HashMap::new();
        for (id, names) in BUILTINS {
            for alias in names.split('|') {
                builtins.insert(normalized(alias), id.to_string());
            }
        }
        let mut prefixes = cfg
            .prefixes
            .iter()
            .map(|s| normalized(s))
            .collect::<Vec<_>>();
        prefixes.sort_by_key(|p| std::cmp::Reverse(p.len()));
        let mut replacements = vec![];
        let mut rule = |a: &str, b: &str| {
            replacements.push((
                a.split_whitespace().map(normalized).collect::<Vec<_>>(),
                b.to_string(),
            ))
        };
        for [a, b] in &cfg.dictionary {
            rule(a, b)
        }
        if cfg.style == Style::Developer {
            for (a, b) in TECH {
                rule(a, b)
            }
        }
        for f in &cfg.fillers {
            rule(f, "")
        }
        replacements.sort_by_key(|(a, _)| std::cmp::Reverse(a.len()));
        Self {
            cfg,
            builtins,
            prefixes,
            replacements,
            ..Default::default()
        }
    }
    pub fn format(&self, raw: &str) -> String {
        if self.cfg.style == Style::Raw {
            return raw.to_string();
        }
        let parts = raw.split_whitespace().collect::<Vec<_>>();
        let keys = parts.iter().map(|s| normalized(s)).collect::<Vec<_>>();
        let mut out = String::new();
        let mut i = 0;
        while i < parts.len() {
            let start = i;
            let next = if let Some((key, val)) = self
                .replacements
                .iter()
                .find(|(key, _)| keys[i..].starts_with(key))
            {
                i += key.len();
                if val.is_empty() {
                    continue;
                }
                let last = parts[i - 1];
                let first = parts[start];
                let l = first.trim_start_matches(['(', '“', '"']);
                let r = last.trim_end_matches(['.', ',', '!', '?', ':', ';', '।', '”', ')', '"']);
                format!(
                    "{}{}{}",
                    &first[..first.len() - l.len()],
                    val,
                    &last[r.len()..]
                )
            } else {
                i += 1;
                parts[start].to_owned()
            };
            if !out.is_empty()
                && !next.starts_with([',', '.', '!', '?', ':', ';', '।', ')', '”'])
                && !out.ends_with(['(', '“'])
            {
                out.push(' ')
            }
            for ch in next.chars() {
                if matches!(ch, ',' | '।' | '?' | '!') && out.ends_with(ch) {
                    continue;
                }
                out.push(match self.cfg.digits.as_str() {
                    "bn" if ch.is_ascii_digit() => {
                        char::from_u32('০' as u32 + ch as u32 - 48).unwrap()
                    }
                    "en" if ('০'..='৯').contains(&ch) => {
                        char::from_u32(48 + ch as u32 - '০' as u32).unwrap()
                    }
                    _ => ch,
                });
            }
        }
        if self.cfg.capitalize
            && self.cfg.style == Style::Smart
            && out.starts_with(|c: char| c.is_ascii_lowercase())
        {
            out[..1].make_ascii_uppercase();
        }
        if self.cfg.punctuation
            && self.cfg.style == Style::Smart
            && out.ends_with(|c: char| c.is_alphanumeric() || ('\u{980}'..='\u{9ff}').contains(&c))
        {
            out.push(
                if out.chars().any(|c| ('\u{980}'..='\u{9ff}').contains(&c)) {
                    '।'
                } else {
                    '.'
                },
            );
        }
        out
    }
    fn remember(&mut self) {
        if self.undo.len() == 16 {
            self.undo.remove(0);
        }
        self.undo.push(self.text.clone());
        self.redo.clear();
    }
    fn append(&mut self, s: &str, space: bool) {
        if s.is_empty() {
            return;
        }
        self.remember();
        if space
            && !self.text.is_empty()
            && !self.text.ends_with(char::is_whitespace)
            && !self.text.ends_with(['(', '“', '@', '#', '/', '-'])
            && !s.starts_with([',', '.', '।', '!', '?', ')', '”'])
        {
            self.text.push(' ')
        }
        self.text.push_str(s);
    }
    fn action(&self, name: &str) -> Option<Action> {
        if let Some(id) = self.builtins.get(name) {
            return Some(Action {
                id: id.clone(),
                ..Default::default()
            });
        }
        self.cfg
            .commands
            .iter()
            .find(|c| c.enabled && c.aliases.iter().any(|a| normalized(a) == name))
            .map(|c| {
                let (id, value) = if c.action == "builtin" {
                    (c.value.clone(), String::new())
                } else {
                    (c.action.clone(), c.value.clone())
                };
                Action {
                    id,
                    value,
                    confirm: c.confirm,
                }
            })
    }
    pub fn pending(&self) -> bool {
        self.pending.is_some()
    }

    /// Whether the open words may be typed at once: plain dictation that no
    /// command can change.
    pub fn plain_partial(&self, partial: &str) -> bool {
        if self.paused || self.stopped || self.canceled {
            return false;
        }
        if self.cfg.style != Style::Raw || self.pending.is_some() {
            return false;
        }
        match self.cfg.mode {
            Mode::Dictation => true,
            Mode::Hybrid if !self.cfg.direct => {
                let token = normalized(partial.split_whitespace().next().unwrap_or(""));
                !token.is_empty() && !self.prefixes.iter().any(|p| p.starts_with(token.as_str()))
            }
            _ => false,
        }
    }
    pub fn expire(&mut self, ms: u64) {
        if self
            .confirmation
            .as_ref()
            .is_some_and(|(_, until)| ms > *until)
        {
            self.confirmation = None;
            self.feedback = "Confirmation expired".into()
        }
        if self.pending.as_ref().is_some_and(|(_, until)| ms > *until) {
            let (raw, _) = self.pending.take().unwrap();
            if self.cfg.mode == Mode::Hybrid && self.cfg.fallback && !self.paused {
                self.append(&raw, true)
            }
            self.feedback = "Command timed out".into();
        }
    }
    pub fn utterance(&mut self, session: u64, index: u64, raw: &str, ms: u64, pause: u64) {
        if (session, index) <= self.last_id || self.stopped {
            return;
        }
        self.last_id = (session, index);
        self.expire(ms);
        let mut spoken = raw.trim().to_owned();
        if spoken.is_empty() {
            return;
        }
        let name = normalized(&spoken);
        let mut key = name.as_str();
        let mut prefixed = false;
        if self.cfg.mode != Mode::Dictation {
            if let Some((prefix, _)) = self.pending.take() {
                spoken = format!("{prefix} {spoken}");
                prefixed = true;
            } else {
                for p in &self.prefixes {
                    if key == p && self.cfg.mode == Mode::Hybrid {
                        self.pending = Some((spoken, ms + self.cfg.timeout_ms));
                        self.feedback = "Waiting for command".into();
                        return;
                    }
                    if let Some(rest) = key
                        .strip_prefix(p.as_str())
                        .and_then(|s| s.strip_prefix(' '))
                    {
                        key = rest;
                        prefixed = true;
                        break;
                    }
                }
            }
            let act = self.action(key);
            // A layout command and its following words may share one ASR
            // segment. Only split explicit, harmless layout commands.
            if prefixed && !self.paused && self.cfg.mode == Mode::Hybrid && act.is_none() {
                for (end, _) in key.match_indices(' ').take(3) {
                    if let Some(id) = self.builtins.get(&key[..end])
                        && matches!(id.as_str(), "newline" | "paragraph" | "tab")
                    {
                        let count = normalized(&spoken)
                            .split_whitespace()
                            .count()
                            .saturating_sub(key[end..].split_whitespace().count());
                        // Count normalized command tokens only. Preserve the original
                        // spelling and punctuation of the remaining speech.
                        let mut rest = spoken.as_str();
                        let mut seen = 0;
                        while seen < count && !rest.is_empty() {
                            rest = rest.trim_start();
                            let boundary = rest.find(char::is_whitespace).unwrap_or(rest.len());
                            seen += normalized(&rest[..boundary]).split_whitespace().count();
                            rest = &rest[boundary..];
                        }
                        if seen == count && !rest.trim().is_empty() {
                            self.confirmation = None;
                            self.append(literal(id).unwrap(), false);
                            let text = self.format(rest.trim_start());
                            self.append(&text, false);
                            self.feedback.clear();
                            return;
                        }
                    }
                }
            }
            let direct = self.cfg.direct && act.as_ref().is_some_and(|a| literal(&a.id).is_some());
            if (self.cfg.mode == Mode::Command || prefixed || direct)
                && let Some(a) = act
            {
                if self.paused && !matches!(a.id.as_str(), "resume" | "stop" | "cancel") {
                    return;
                }
                if a.id == "confirm" {
                    if let Some((mut pending, until)) = self.confirmation.take()
                        && ms <= until
                    {
                        pending.confirm = false;
                        self.execute(pending)
                    } else {
                        self.feedback = "No pending command".into()
                    }
                } else if a.confirm
                    || matches!(
                        a.id.as_str(),
                        "clear" | "app" | "url" | "calculator" | "settings" | "files" | "browser"
                    )
                {
                    self.feedback = format!("Confirm {} {} within 8 seconds", a.id, a.value);
                    self.confirmation = Some((a, ms + 8000));
                } else {
                    self.confirmation = None;
                    self.execute(a)
                }
                return;
            }
            if self.cfg.mode == Mode::Command || self.paused || prefixed && !self.cfg.fallback {
                self.feedback = "Unrecognized command".into();
                return;
            }
        }
        self.confirmation = None;
        self.feedback.clear();
        let s = self.format(&spoken);
        if self.cfg.paragraph_ms > 0
            && pause >= self.cfg.paragraph_ms
            && !self.text.is_empty()
            && !self.text.ends_with('\n')
            && self.cfg.style != Style::Raw
        {
            self.text.push_str("\n\n")
        }
        self.append(&s, true);
    }
    fn execute(&mut self, mut a: Action) {
        let id = a.id.as_str();
        self.feedback = format!("Command · {id}");
        if id == "clear" {
            self.remember();
            self.text.clear();
            return;
        }
        if let Some(s) = literal(id) {
            if matches!(id, "comma" | "period" | "dari" | "question" | "exclaim")
                && self.text.ends_with(['.', ',', '।', '?', '!'])
            {
                self.remember();
                self.text.pop();
                self.text.push_str(s);
            } else {
                self.append(s, matches!(id, "left" | "quote"))
            }
            return;
        }
        match id {
            "text" => self.append(&a.value, true),
            "word" | "backspace" | "sentence" => {
                self.remember();
                let t = self.text.trim_end();
                let new = match id {
                    "backspace" => self
                        .text
                        .graphemes(true)
                        .next_back()
                        .map_or(0, |v| self.text.len() - v.len()),
                    "word" => t.rfind(char::is_whitespace).unwrap_or(0),
                    _ => {
                        let part = t.trim_end_matches(['.', '।', '?', '!']);
                        part.rmatch_indices(['.', '।', '?', '!'])
                            .next()
                            .map_or(0, |(i, s)| i + s.len())
                    }
                };
                self.text.truncate(new);
            }
            "undo" => {
                if let Some(s) = self.undo.pop() {
                    self.redo.push(std::mem::replace(&mut self.text, s))
                }
            }
            "redo" => {
                if let Some(s) = self.redo.pop() {
                    self.undo.push(std::mem::replace(&mut self.text, s))
                }
            }
            "pause" => {
                self.paused = true;
                self.feedback = "Paused · microphone listening for resume".into()
            }
            "resume" => self.paused = false,
            "stop" => self.stopped = true,
            "cancel" => {
                self.stopped = true;
                self.canceled = true;
                self.text.clear();
                self.actions.clear();
            }
            "raw" | "smart" | "developer" | "command" | "dictation" | "hybrid" => {
                let mut cfg = self.cfg.clone();
                match id {
                    "raw" => cfg.style = Style::Raw,
                    "smart" => cfg.style = Style::Smart,
                    "developer" => cfg.style = Style::Developer,
                    "hybrid" => cfg.mode = Mode::Hybrid,
                    "command" => cfg.mode = Mode::Command,
                    _ => cfg.mode = Mode::Dictation,
                }
                let new = Self::new(cfg);
                self.cfg = new.cfg;
                self.replacements = new.replacements;
                self.actions.push(a);
            }
            "copy" => {
                a.value = self.text.clone();
                self.actions.push(a)
            }
            _ => self.actions.push(a),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn hybrid() -> Pipeline {
        Pipeline::new(Profile {
            mode: Mode::Hybrid,
            ..Default::default()
        })
    }
    #[test]
    fn ordinary_speech() {
        let mut p = Pipeline::new(Profile::default());
        p.cfg.validate().unwrap();
        p.utterance(1, 1, "command new line", 0, 0);
        assert_eq!(p.text, "command new line")
    }
    #[test]
    fn next_line_then_speech() {
        let mut p = hybrid();
        for (i, words) in [
            "hello",
            "command next line",
            "world",
            "command new paragraph",
            "again",
        ]
        .iter()
        .enumerate()
        {
            p.utterance(1, i as u64 + 1, words, 0, 0);
        }
        assert_eq!(p.text, "hello\nworld\n\nagain");
        p.utterance(1, 6, "Command new line. Keep these words.", 0, 0);
        assert_eq!(p.text, "hello\nworld\n\nagain\nKeep these words.");
        p.utterance(1, 7, "command next line It's 3.14", 0, 0);
        assert!(p.text.ends_with("\nIt's 3.14"));
    }
    #[test]
    fn duplicate_and_repeat() {
        let mut p = hybrid();
        for i in [1, 1, 2] {
            p.utterance(1, i, "Command new line.", 10, 0)
        }
        assert_eq!(p.text, "\n\n");
    }
    #[test]
    fn prefix_and_grapheme() {
        let mut p = hybrid();
        p.utterance(1, 1, "কি", 0, 0);
        p.utterance(1, 2, "কমান্ড", 20, 0);
        assert!(p.pending());
        p.utterance(1, 3, "ব্যাকস্পেস।", 80, 0);
        assert!(p.text.is_empty());
        p.utterance(1, 4, "command undo", 90, 0);
        assert_eq!(p.text, "কি");
        p.utterance(1, 5, "command redo", 100, 0);
        assert!(p.text.is_empty())
    }
    #[test]
    fn expiry() {
        let mut p = hybrid();
        p.utterance(1, 1, "command", 1, 0);
        p.expire(5000);
        assert_eq!(p.text, "command");
        p.utterance(1, 2, "delete last word", 5200, 0);
        assert!(p.text.contains("delete"))
    }
    #[test]
    fn alias_conflict() {
        let mut p = Profile::default();
        p.commands.push(Custom {
            name: "Closing".into(),
            aliases: vec!["New line!".into()],
            action: "text".into(),
            value: "Thanks".into(),
            enabled: true,
            confirm: false,
        });
        assert!(p.validate().is_err());
        p.commands[0].aliases[0] = "my closing".into();
        p.validate().unwrap();
        p.mode = Mode::Hybrid;
        let mut pipe = Pipeline::new(p);
        pipe.utterance(1, 1, "command my closing", 0, 0);
        assert_eq!(pipe.text, "Thanks")
    }
    #[test]
    fn timing_commands() {
        let mut p = hybrid();
        let start = std::time::Instant::now();
        for i in 1..=10000 {
            p.utterance(
                1,
                i,
                if i % 2 == 1 {
                    "command pause dictation"
                } else {
                    "command resume dictation"
                },
                i,
                0,
            );
            assert_eq!(p.paused, i % 2 == 1)
        }
        println!("TIMING 10000 committed commands {:?}", start.elapsed())
    }
}
#[test]
fn clear_needs_fresh_confirmation() {
    let mut p = Pipeline::new(Profile {
        mode: Mode::Hybrid,
        ..Default::default()
    });
    for (i, (raw, time)) in [
        ("hello", 0),
        ("command clear dictated text", 1),
        ("command confirm", 9000),
        ("command clear dictated text", 9100),
    ]
    .into_iter()
    .enumerate()
    {
        p.utterance(1, i as u64 + 1, raw, time, 0);
        assert_eq!(p.text, "hello")
    }
    p.utterance(1, 5, "command confirm", 9300, 0);
    assert_eq!(p.text, "");
    assert!(p.actions.is_empty())
}
