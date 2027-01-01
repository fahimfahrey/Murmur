//! Which words can be written while the user still speaks. The model often
//! changes its mind about the newest words, and what is written into another
//! program stays: so the last few wait.

/// This many of the newest words wait.
const WAIT: usize = 3;

#[derive(Default)]
pub struct Steady {
    /// All that was given out to be written. It only grows.
    pub out: String,
    /// The words of the open sentence at the last look.
    before: Vec<String>,
    /// Those of them that were given out, as they were then.
    given: Vec<String>,
}

impl Steady {
    /// The open sentence as the model hears it now. Each word has its space
    /// before it, where the language has one.
    pub fn open(&mut self, words: Vec<String>) {
        let same = words.iter().zip(&self.before).take_while(|(a, b)| a == b);
        let safe = same.count().min(words.len().saturating_sub(WAIT));
        for word in words.iter().take(safe).skip(self.given.len()) {
            self.out.push_str(word);
            self.given.push(word.clone());
        }
        self.before = words;
    }

    /// These words are for sure now.
    pub fn sure(&mut self, words: &[String]) {
        for word in &words[self.met(words)..] {
            self.out.push_str(word);
        }
        // What was given of the sentence after this one.
        self.given.drain(..words.len().min(self.given.len()));
        self.before.clear();
    }

    /// How many of the sure words are written already: up to the last one
    /// given, which may have moved a little.
    fn met(&self, words: &[String]) -> usize {
        let count = self.given.len();
        let Some(last) = self.given.last() else {
            return 0;
        };
        if count <= words.len() {
            for place in [count, count + 1, count.wrapping_sub(1)] {
                if place > 0
                    && words
                        .get(place - 1)
                        .is_some_and(|word| bare(word) == bare(last))
                {
                    return place;
                }
            }
        }
        count.min(words.len())
    }
}

fn bare(word: &str) -> String {
    word.to_lowercase()
        .trim_matches(|one: char| one.is_whitespace() || one.is_ascii_punctuation() || one == '।')
        .to_owned()
}

pub fn delta(written: &mut String, words: &str) -> Option<String> {
    if let Some(delta) = words.strip_prefix(written.as_str()) {
        if delta.is_empty() {
            return None;
        }
        written.push_str(delta);
        return Some(delta.to_owned());
    }
    // A decoder commit can momentarily omit the start of the next
    // sentence. Keep the delivery cursor until that partial returns.
    if !words.is_empty() && written.starts_with(words) {
        return None;
    }
    // A command or a final hypothesis can revise text already delivered.
    // Rebase without deleting or replaying anything in the external editor.
    let previous = written.trim_end();
    let old = previous.trim_end_matches(['.', ',', '!', '?', '।']);
    let suffix = if let Some(rest) = words.strip_prefix(old) {
        rest.trim_start_matches(['.', ',', '!', '?', '।'])
    } else {
        let mut tail = words;
        for _ in previous.split_whitespace() {
            tail = tail.trim_start();
            tail = &tail[tail.find(char::is_whitespace).unwrap_or(tail.len())..];
            if tail.is_empty() {
                break;
            }
        }
        tail
    };
    written.clear();
    written.push_str(words);
    (!suffix.is_empty()).then(|| suffix.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn boundary_does_not_replay_the_next_sentence() {
        let mut sent = String::from("First. next words");
        assert_eq!(delta(&mut sent, "First."), None);
        assert_eq!(
            delta(&mut sent, "First. Next words here.").as_deref(),
            Some(" here.")
        );
    }

    fn words(text: &str) -> Vec<String> {
        text.split(' ').map(|word| format!(" {word}")).collect()
    }

    #[test]
    fn the_newest_words_wait_and_each_is_written_once() {
        let mut steady = Steady::default();
        steady.open(words("I want a cat"));
        assert_eq!(steady.out, "");
        steady.open(words("I want a car to"));
        assert_eq!(steady.out, " I want");
        steady.open(words("I want a car today please"));
        assert_eq!(steady.out, " I want a");
        steady.sure(&words("I want a car today, please."));
        assert_eq!(steady.out, " I want a car today, please.");
        steady.open(words("And one more thing"));
        steady.sure(&words("And one."));
        assert_eq!(steady.out, " I want a car today, please. And one.");
    }

    #[test]
    fn a_word_that_came_or_went_is_no_trouble() {
        let mut steady = Steady::default();
        steady.open(words("we go home now or not"));
        steady.open(words("we go home now or not"));
        assert_eq!(steady.out, " we go home");
        steady.sure(&words("we all go home now."));
        assert_eq!(steady.out, " we go home now.");
        // The sentence ends, but words after it were given too.
        steady.open(words("yes. and then we went to town"));
        steady.open(words("yes. and then we went to town"));
        steady.sure(&words("yes."));
        steady.sure(&words("and then we went to town."));
        assert_eq!(
            steady.out,
            " we go home now. yes. and then we went to town."
        );
    }
}
