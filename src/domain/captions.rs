//! Turns overlapping readings of the audio into confirmed captions and a tail that can change.
//!
//! Words are confirmed when two readings in a row agree on them, in order, right after the text
//! that is already confirmed. A hard name can be read differently every time, so a few disputed
//! words are settled by the newest reading once both agree on the words after them.

use std::sync::Arc;

use super::audio::Interval;

/// Longer sentences are split, so that captions stay readable.
const MOST_WORDS: usize = 30;
/// How much confirmed text to compare with. A window holds far fewer words.
const REMEMBERED: usize = 80;

/// The most words in a row that the newest reading may settle.
const MOST_DISPUTED: usize = 5;
/// How many words both readings must share right after the disputed ones.
const SETTLING: usize = 3;

const MATCH: i32 = 3;
const MISMATCH: i32 = -1;
const SKIP: i32 = -2;

#[derive(Debug, Clone, PartialEq)]
pub struct Caption {
    /// The approximate sample position of the first word.
    pub start: u64,
    pub text: Arc<str>,
    pub confirmed: bool,
    /// Milliseconds of audio missing just before this caption.
    pub gap_before: Option<u64>,
}

/// The caption still being spoken.
#[derive(Debug, Clone, PartialEq)]
pub struct Tail {
    pub start: u64,
    pub confirmed: String,
    pub provisional: String,
    pub gap_before: Option<u64>,
}

#[derive(Debug, Clone, PartialEq)]
struct Word {
    shown: String,
    /// Lowercase letters and digits only, for comparing.
    plain: String,
    at: u64,
}

#[derive(Debug, Default)]
pub struct Assembly {
    captions: Vec<Caption>,
    /// Confirmed words of the caption still being spoken.
    open: Vec<Word>,
    /// The newest confirmed words, including those in `open`.
    confirmed: Vec<String>,
    /// Words of the last reading that are not confirmed.
    tail: Vec<Word>,
    gap: Option<u64>,
    /// Where a silent window began. Later windows from there on hold no earlier words.
    silent_from: Option<u64>,
    last_end: u64,
    /// Words that first appear in the next reading were said after this.
    heard: u64,
    /// The last reading shared no words with the text before it.
    lost: bool,
}

impl Assembly {
    pub fn captions(&self) -> &[Caption] {
        &self.captions
    }

    pub fn tail(&self) -> Option<Tail> {
        let first = self.open.first().or(self.tail.first())?;
        Some(Tail {
            start: first.at,
            confirmed: joined(&self.open),
            provisional: joined(&self.tail),
            gap_before: self.gap,
        })
    }

    /// Applies the text read from one window. Windows arrive in order.
    pub fn read(&mut self, interval: Interval, text: &str) {
        let mut words = words(interval, text);
        if words.is_empty() {
            self.silent_from = Some(interval.start);
            self.heard = interval.end;
            return;
        }
        for word in &mut words {
            word.at = word.at.max(self.heard);
        }
        let silent = self
            .silent_from
            .take()
            .is_some_and(|from| interval.start >= from);
        // An empty reading was a mistake if the text goes on as before. One word could be a repeat.
        let apart = interval.start >= self.last_end
            || (silent
                && !matches!(self.locate(&words), Place::After { score, .. } if score >= 2 * MATCH));
        self.last_end = interval.end;
        if apart {
            self.close();
        }
        if self.confirmed.is_empty() && self.tail.is_empty() {
            self.heard = interval.end;
            self.tail = words;
            return;
        }
        match self.locate(&words) {
            Place::After {
                aged_out,
                next,
                clear,
                ..
            } => {
                self.lost = false;
                if aged_out > 0 {
                    // These words left the window before two readings agreed on them.
                    let rest = self.tail.split_off(aged_out);
                    self.close();
                    self.tail = rest;
                }
                for (word, known) in words[next..].iter_mut().zip(&self.tail) {
                    word.at = known.at;
                }
                self.heard = interval.end;
                let new = &words[next..];
                let agreed = if clear {
                    let same = shared(&self.tail, new);
                    same + settled(&self.tail[same..], &new[same..])
                } else {
                    0
                };
                self.tail = new[agreed..].to_vec();
                for word in words.into_iter().skip(next).take(agreed) {
                    self.confirm(word);
                }
            }
            // One odd reading is ignored. After a second one, the old text is out of reach.
            Place::Unknown if self.lost => {
                self.close();
                self.heard = interval.end;
                self.tail = words;
            }
            Place::Unknown => self.lost = true,
        }
    }

    /// Records missing audio. Text on either side is never joined.
    pub fn gap(&mut self, interval: Interval) {
        self.close();
        self.gap = Some(self.gap.unwrap_or(0) + interval.millis());
    }

    /// Ends the current caption, keeping words that were never confirmed as their own caption.
    pub fn close(&mut self) {
        let open = std::mem::take(&mut self.open);
        self.push(&open, true);
        let tail = std::mem::take(&mut self.tail);
        self.push(&tail, false);
        self.confirmed.clear();
        self.lost = false;
    }

    fn push(&mut self, words: &[Word], confirmed: bool) {
        let Some(first) = words.first() else {
            return;
        };
        let earliest = self.captions.last().map_or(0, |caption| caption.start);
        self.captions.push(Caption {
            start: first.at.max(earliest),
            text: joined(words).into(),
            confirmed,
            gap_before: self.gap.take(),
        });
    }

    fn confirm(&mut self, word: Word) {
        let ends = word
            .shown
            .trim_end_matches(['"', '”', '’', ')'])
            .ends_with(['.', '?', '!']);
        self.confirmed.push(word.plain.clone());
        if self.confirmed.len() > REMEMBERED {
            self.confirmed.remove(0);
        }
        self.open.push(word);
        if ends || self.open.len() == MOST_WORDS {
            let open = std::mem::take(&mut self.open);
            self.push(&open, true);
        }
    }

    /// Finds where the text after the confirmed words starts in a new reading.
    ///
    /// Aligns the known text (confirmed words, then the tail) with the reading. The reading may
    /// begin partway through the known text and run past its end.
    fn locate(&self, reading: &[Word]) -> Place {
        let known: Vec<&str> = self
            .confirmed
            .iter()
            .map(String::as_str)
            .chain(self.tail.iter().map(|word| word.plain.as_str()))
            .collect();
        let columns = reading.len() + 1;
        let mut scores = vec![0; (known.len() + 1) * columns];
        // The first known word that a path ending here compares with.
        let mut starts: Vec<usize> = (0..=known.len())
            .flat_map(|row| std::iter::repeat_n(row, columns))
            .collect();
        // The reading's position when a path passed the last confirmed word.
        let mut nexts = vec![0; scores.len()];
        let mut matched = vec![false; scores.len()];
        for row in 0..=known.len() {
            for column in 1..columns {
                let at = row * columns + column;
                let mut from = at - 1;
                let mut score = scores[from] + SKIP;
                let mut same = false;
                if row > 0 {
                    same = known[row - 1] == reading[column - 1].plain;
                    let step = if same { MATCH } else { MISMATCH };
                    let diagonal = at - columns - 1;
                    if scores[diagonal] + step >= score {
                        (from, score) = (diagonal, scores[diagonal] + step);
                    }
                    let up = at - columns;
                    if scores[up] + SKIP > score {
                        (from, score) = (up, scores[up] + SKIP);
                    }
                }
                let moved_row = from / columns != row;
                scores[at] = score;
                starts[at] = starts[from];
                matched[at] = matched[from] || (same && from == at.wrapping_sub(columns + 1));
                nexts[at] = if moved_row && row == self.confirmed.len() {
                    column
                } else {
                    nexts[from]
                };
            }
        }
        // Either side may run on past the other's end, but the confirmed words must be passed.
        let last_row = known.len() * columns;
        let ends = (0..columns)
            .map(|column| last_row + column)
            .chain((self.confirmed.len()..known.len()).map(|row| row * columns + columns - 1))
            .filter(|end| matched[*end]);
        let Some(best) = ends.clone().max_by_key(|end| scores[*end]) else {
            return Place::Unknown;
        };
        if scores[best] <= 0 {
            return Place::Unknown;
        }
        let mut places = ends
            .filter(|end| scores[*end] == scores[best])
            .map(|end| (starts[end].saturating_sub(self.confirmed.len()), nexts[end]));
        let first = places.next().unwrap_or_default();
        let (aged_out, next) = places.clone().fold(first, |a, b| a.min(b));
        Place::After {
            aged_out,
            next,
            clear: places.all(|place| place == first),
            score: scores[best],
        }
    }
}

/// How many words both begin with.
fn shared(old: &[Word], new: &[Word]) -> usize {
    let pairs = old.iter().zip(new);
    pairs
        .take_while(|(old, new)| old.plain == new.plain)
        .count()
}

/// How many words of the newest reading stand although it begins differently: the disputed ones
/// and those after them that both share. Takes the shortest dispute.
fn settled(old: &[Word], new: &[Word]) -> usize {
    let most = |words: &[Word]| words.len().min(MOST_DISPUTED);
    let skips = (0..=most(old)).flat_map(|a| (0..=most(new)).map(move |b| (a, b)));
    skips
        .map(|(a, b)| (a + b, b + shared(&old[a..], &new[b..]), b))
        .filter(|(_, end, b)| end - b >= SETTLING)
        .min_by_key(|(skipped, ..)| *skipped)
        .map_or(0, |(_, end, _)| end)
}

enum Place {
    After {
        /// Words of the tail from before the reading begins.
        aged_out: usize,
        /// The first word of the reading after the confirmed text.
        next: usize,
        /// Repeated words can fit in more than one place. Then nothing is confirmed.
        clear: bool,
        /// How well the texts fit. Each shared word adds [`MATCH`].
        score: i32,
    },
    Unknown,
}

fn words(interval: Interval, text: &str) -> Vec<Word> {
    let mut words: Vec<Word> = Vec::new();
    for shown in text.split_whitespace() {
        let plain: String = shown
            .chars()
            .filter(|letter| letter.is_alphanumeric())
            .flat_map(char::to_lowercase)
            .collect();
        match words.last_mut() {
            // A dash on its own belongs to the word before it.
            Some(last) if plain.is_empty() => {
                last.shown.push(' ');
                last.shown.push_str(shown);
            }
            None if plain.is_empty() => {}
            _ => words.push(Word {
                shown: shown.to_owned(),
                plain,
                at: 0,
            }),
        }
    }
    let count = words.len() as u64;
    for (index, word) in words.iter_mut().enumerate() {
        word.at = interval.start + interval.samples() * index as u64 / count;
    }
    words
}

fn joined(words: &[Word]) -> String {
    let shown: Vec<_> = words.iter().map(|word| word.shown.as_str()).collect();
    shown.join(" ")
}

#[cfg(test)]
mod tests {
    use super::super::audio::SAMPLE_RATE;
    use super::*;

    fn seconds(start: u64, end: u64) -> Interval {
        Interval::new(start * SAMPLE_RATE, end * SAMPLE_RATE)
    }

    /// Six-second windows that end a second apart, starting at the sixth second.
    fn read_all(readings: &[&str]) -> Assembly {
        let mut assembly = Assembly::default();
        for (second, text) in (0..).zip(readings) {
            assembly.read(seconds(second, second + 6), text);
        }
        assembly
    }

    fn shown(assembly: &Assembly) -> (Vec<(&str, bool)>, String, String) {
        let captions = assembly
            .captions()
            .iter()
            .map(|caption| (&*caption.text, caption.confirmed))
            .collect();
        let tail = assembly.tail();
        let (confirmed, provisional) = tail
            .map(|tail| (tail.confirmed, tail.provisional))
            .unwrap_or_default();
        (captions, confirmed, provisional)
    }

    #[test]
    fn two_readings_confirm_only_the_words_they_share_from_the_start() {
        let assembly = read_all(&["Saka finds rise", "Saka finds Rice in space"]);
        assert_eq!(
            shown(&assembly),
            (vec![], "Saka finds".into(), "Rice in space".into())
        );
        let assembly = read_all(&["Paul finds Rice", "Hall finds Rice"]);
        assert_eq!(
            shown(&assembly),
            (vec![], String::new(), "Hall finds Rice".into())
        );
    }

    #[test]
    fn a_name_that_is_read_differently_each_time_holds_nothing_back() {
        // From a real recording of Hull City and Liverpool.
        let readings = [
            "Sobers lie. And Gamora fires that in",
            "Sobers lie. Ngamor. Fires that in. Isaac off.",
            "Sobers lie. Engamoa. Fires that in. Isaac off. How did",
        ];
        let assembly = read_all(&readings);
        let (captions, confirmed, provisional) = shown(&assembly);
        let expected = ["Sobers lie.", "Ngamor.", "Fires that in.", "Isaac off."];
        assert_eq!(captions, expected.map(|text| (text, true)));
        assert_eq!((&*confirmed, &*provisional), ("", "How did"));
        // Two shared words are not enough, and neither are words after a long dispute.
        for (old, new) in [
            ("Paul to Rice", "Hall to Rice"),
            (
                "one two three four five six to Rice again",
                "a b c d e f to Rice again",
            ),
        ] {
            let assembly = read_all(&[old, new]);
            let (captions, confirmed, _) = shown(&assembly);
            assert!(captions.iter().all(|(_, confirmed)| !confirmed));
            assert_eq!(confirmed, "");
        }
    }

    #[test]
    fn a_repeated_word_is_confirmed_once_for_each_time_it_is_said() {
        let assembly = read_all(&[
            "Saka finds Rice",
            "Saka finds Rice",
            "finds Rice, Rice shoots",
            "Rice, Rice shoots wide",
        ]);
        assert_eq!(
            shown(&assembly),
            (vec![], "Saka finds Rice Rice shoots".into(), "wide".into())
        );
    }

    #[test]
    fn an_unclear_repeat_is_provisional_until_two_readings_hold_it() {
        let assembly = read_all(&["Rice", "Rice", "Rice Rice"]);
        assert_eq!(shown(&assembly), (vec![], "Rice".into(), "Rice".into()));
        let assembly = read_all(&["Rice", "Rice", "Rice Rice", "Rice Rice"]);
        assert_eq!(shown(&assembly), (vec![], "Rice Rice".into(), "".into()));
    }

    #[test]
    fn confirmed_words_stay_when_a_later_reading_differs() {
        let assembly = read_all(&[
            "He slips it wide to Oakafor",
            "He slips it wide to Oakafor who",
            "slips it wide to Okafor who takes",
            "it wide to Okafor who takes a touch",
        ]);
        assert_eq!(
            shown(&assembly),
            (
                vec![],
                "He slips it wide to Oakafor who takes".into(),
                "a touch".into()
            )
        );
    }

    #[test]
    fn a_window_that_starts_inside_a_word_changes_nothing_before_it() {
        let assembly = read_all(&[
            "Arsenal win it back in midfield",
            "Arsenal win it back in midfield and look",
            "nal win it back in midfield and look to break",
        ]);
        assert_eq!(
            shown(&assembly),
            (
                vec![],
                "Arsenal win it back in midfield and look".into(),
                "to break".into()
            )
        );
    }

    #[test]
    fn sentences_become_captions_with_rising_times() {
        let assembly = read_all(&[
            "What a chance. The manager",
            "What a chance. The manager cannot",
            "a chance. The manager cannot believe it.",
            "The manager cannot believe it.",
        ]);
        assert_eq!(
            shown(&assembly).0,
            [
                ("What a chance.", true),
                ("The manager cannot believe it.", true)
            ]
        );
        let captions = assembly.captions();
        assert!(captions[0].start < captions[1].start);
    }

    #[test]
    fn a_word_keeps_the_time_it_was_first_read() {
        let mut assembly = Assembly::default();
        assembly.read(seconds(0, 11), "");
        // The window holds eleven seconds of silence, so the words are from its last second.
        assembly.read(seconds(0, 12), "Good hands.");
        assert_eq!(assembly.tail().unwrap().start, 11 * SAMPLE_RATE);
        assembly.read(seconds(8, 20), "Good hands.");
        assembly.read(seconds(9, 21), "Good hands. Corner");
        assembly.read(seconds(10, 22), "Good hands. Corner");
        assert_eq!(assembly.captions()[0].start, 11 * SAMPLE_RATE);
        assert_eq!(assembly.tail().unwrap().start, 20 * SAMPLE_RATE);
        // The first reading that shares no words is ignored, so the second counts from before it.
        assembly.read(seconds(11, 23), "Saka shoots");
        assembly.read(seconds(12, 24), "Saka shoots wide");
        assert_eq!(assembly.tail().unwrap().start, 22 * SAMPLE_RATE);
    }

    #[test]
    fn words_that_leave_the_window_unconfirmed_are_kept_and_marked() {
        let assembly = read_all(&[
            "Paul to Rice forward",
            "Hall to Rice onward",
            "Rice onward again now",
        ]);
        let (captions, confirmed, provisional) = shown(&assembly);
        assert_eq!(captions, [("Hall to", false)]);
        assert_eq!(confirmed, "Rice onward");
        assert_eq!(provisional, "again now");
    }

    #[test]
    fn silence_and_odd_readings_neither_confirm_nor_erase() {
        let mut assembly = read_all(&["Good hands", ""]);
        assert_eq!(shown(&assembly), (vec![], "".into(), "Good hands".into()));
        assembly.read(seconds(2, 8), "Thank you");
        assembly.read(seconds(3, 9), "Thank you all");
        assert_eq!(
            shown(&assembly),
            (
                vec![("Good hands", false)],
                "Thank you".into(),
                "all".into()
            )
        );

        let assembly = read_all(&[
            "Good hands there",
            "Good hands there",
            "Bzz",
            "there from him",
        ]);
        assert_eq!(
            shown(&assembly),
            (vec![], "Good hands there".into(), "from him".into())
        );
        let assembly = read_all(&["Good hands", "Good hands", "Corner now", "Corner now taken"]);
        assert_eq!(shown(&assembly).0, [("Good hands", true)]);
        assert_eq!(shown(&assembly).2, "Corner now taken");
    }

    #[test]
    fn an_empty_reading_during_speech_repeats_nothing() {
        let assembly = read_all(&[
            "Saka finds Rice in",
            "Saka finds Rice in space",
            "",
            "Rice in space and shoots",
        ]);
        assert_eq!(
            shown(&assembly),
            (
                vec![],
                "Saka finds Rice in space".into(),
                "and shoots".into()
            )
        );
        // After silence, a single matching word is a new one.
        let assembly = read_all(&["Rice", "Rice", "", "Rice"]);
        assert_eq!(shown(&assembly).0, [("Rice", true)]);
        assert_eq!(shown(&assembly).2, "Rice");
    }

    #[test]
    fn a_gap_separates_text_and_its_length_adds_up() {
        let mut assembly = read_all(&["The corner comes", "The corner comes in from"]);
        assembly.gap(seconds(7, 8));
        assembly.gap(seconds(8, 10));
        assert_eq!(
            shown(&assembly),
            (
                vec![("The corner comes", true), ("in from", false)],
                String::new(),
                String::new()
            )
        );
        // The same words again are new text, because they were said after the gap.
        assembly.read(seconds(10, 11), "in from");
        assembly.read(seconds(10, 12), "in from");
        assert_eq!(assembly.tail().unwrap().gap_before, Some(3000));
        assembly.close();
        assert_eq!(assembly.captions()[2].gap_before, Some(3000));
        assert_eq!(&*assembly.captions()[2].text, "in from");
    }

    #[test]
    fn a_long_sentence_is_split() {
        let text = vec!["word"; MOST_WORDS + 5];
        let numbered: Vec<_> = (0..).zip(text).map(|(i, w)| format!("{w}{i}")).collect();
        let text = numbered.join(" ");
        let assembly = read_all(&[&text, &text]);
        let (captions, confirmed, _) = shown(&assembly);
        assert_eq!(captions.len(), 1);
        assert_eq!(confirmed.split(' ').count(), 5);
    }
}
