//! What a recording keeps of a session: which captions, with which times, and its folder name.

use serde::{Deserialize, Serialize};

use super::audio::Interval;
use super::names::fold;
use super::session::{Check, Snapshot, Translation};

/// Long club names are cut here.
const MOST_LETTERS: usize = 40;

/// One caption.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Line {
    /// About when its first word was said, from the start of the recording.
    pub start_ms: u64,
    pub confirmed: bool,
    /// Audio missing just before it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub missed_before_ms: Option<u64>,
    pub english: String,
    /// `None` if the session corrected nothing at all.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name_check: Option<NameCheck>,
    /// Only if something changed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub corrected: Option<String>,
    /// `None` if the session did not translate.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub translation: Option<Translated>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub korean: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NameCheck {
    Waiting,
    /// Nothing to correct.
    Kept,
    Corrected,
    NotChecked,
    NotConfirmed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Translated {
    Waiting,
    Done,
    Unavailable,
    NotConfirmed,
}

/// The captions that start in `part`. Times count from the sample `zero`.
pub fn lines(snapshot: &Snapshot, part: Interval, zero: u64) -> Vec<Line> {
    let captions = snapshot.captions.iter().enumerate();
    captions
        .filter(|(_, caption)| (part.start..part.end).contains(&caption.start))
        .map(|(index, caption)| {
            let checks = snapshot.checks.as_ref();
            let check = checks.and_then(|checks| checks.list.get(index));
            let corrected = checks.and_then(|checks| checks.corrected(index));
            let list = snapshot.translations.as_ref().map(|all| &all.list);
            let translation = list.and_then(|list| list.get(index));
            Line {
                start_ms: Interval::new(zero, caption.start.max(zero)).millis(),
                confirmed: caption.confirmed,
                missed_before_ms: caption.gap_before,
                english: caption.text.to_string(),
                name_check: check.map(|check| match check {
                    Check::Waiting => NameCheck::Waiting,
                    Check::Kept => NameCheck::Kept,
                    Check::Corrected(_) => NameCheck::Corrected,
                    Check::NotChecked => NameCheck::NotChecked,
                    Check::NotConfirmed => NameCheck::NotConfirmed,
                }),
                corrected: corrected.map(|corrected| corrected.text.to_string()),
                translation: translation.map(|translation| match translation {
                    Translation::Waiting => Translated::Waiting,
                    Translation::Korean(_) => Translated::Done,
                    Translation::Unavailable => Translated::Unavailable,
                    Translation::NotConfirmed => Translated::NotConfirmed,
                }),
                korean: match translation {
                    Some(Translation::Korean(korean)) => Some(korean.text.to_string()),
                    _ => None,
                },
            }
        })
        .collect()
}

/// The line being spoken at a time, if any was before it.
pub fn spoken(lines: &[Line], at_ms: u64) -> Option<usize> {
    let begun = lines.partition_point(|line| line.start_ms <= at_ms);
    begun.checked_sub(1)
}

/// Such as `2027-01-01-2005-hull-city-vs-liverpool`. The names can come from the web, so only
/// plain letters, digits and hyphens are left of them.
pub fn folder_name(time: &str, clubs: Option<[&str; 2]>) -> String {
    let Some([home, away]) = clubs.map(|clubs| clubs.map(plain)) else {
        return format!("{time}-no-match");
    };
    format!("{time}-{home}-vs-{away}")
}

fn plain(name: &str) -> String {
    let words = name.split(|letter: char| !letter.is_alphanumeric() && letter != '\'');
    let words = words.map(|word| {
        let mut word = fold(word);
        word.retain(|letter| letter.is_ascii_alphanumeric());
        word
    });
    let words: Vec<_> = words.filter(|word| !word.is_empty()).collect();
    let mut name = words.join("-");
    name.truncate(MOST_LETTERS);
    let name = name.trim_end_matches('-');
    // Nothing is left of a name in Hangul, for example.
    if name.is_empty() {
        "club".into()
    } else {
        name.into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::audio::SAMPLE_RATE;
    use crate::domain::captions::Caption;
    use crate::domain::names::Corrected;
    use crate::domain::session::{AudioSource, Checks, State, Translations};

    fn snapshot() -> Snapshot {
        let caption = |second: u64, text: &str| Caption {
            start: second * SAMPLE_RATE,
            text: text.into(),
            confirmed: second != 30,
            gap_before: (second == 20).then_some(500),
        };
        let corrected = |text: &str| Corrected {
            text: text.into(),
            names: [].into(),
        };
        Snapshot {
            session: 1,
            state: State::Listening,
            source: AudioSource::SystemAudio,
            captions: vec![
                caption(5, "before"),
                caption(10, "Sacker shoots."),
                caption(20, "Goal!"),
                caption(30, "after"),
            ],
            tail: None,
            checks: Some(Checks {
                list: vec![
                    Check::Kept,
                    Check::Corrected(corrected("Saka shoots.")),
                    Check::NotChecked,
                    Check::NotConfirmed,
                ],
                fixes: vec![None; 4],
                model_missing: false,
            }),
            translations: Some(Translations {
                list: vec![
                    Translation::Waiting,
                    Translation::Korean(corrected("사카가 쏩니다.")),
                    Translation::Unavailable,
                    Translation::NotConfirmed,
                ],
                model_missing: false,
            }),
        }
    }

    #[test]
    fn a_recording_holds_the_captions_that_start_in_it() {
        let second = |at: u64| at * SAMPLE_RATE;
        let part = Interval::new(second(10), second(30));
        let lines = lines(&snapshot(), part, second(8));
        assert_eq!(
            lines,
            [
                Line {
                    start_ms: 2000,
                    confirmed: true,
                    english: "Sacker shoots.".into(),
                    name_check: Some(NameCheck::Corrected),
                    corrected: Some("Saka shoots.".into()),
                    translation: Some(Translated::Done),
                    korean: Some("사카가 쏩니다.".into()),
                    ..Line::default()
                },
                Line {
                    start_ms: 12_000,
                    confirmed: true,
                    missed_before_ms: Some(500),
                    english: "Goal!".into(),
                    name_check: Some(NameCheck::NotChecked),
                    translation: Some(Translated::Unavailable),
                    ..Line::default()
                },
            ]
        );
    }

    #[test]
    fn a_first_word_placed_just_before_the_audio_starts_at_zero() {
        let lines = lines(&snapshot(), Interval::new(0, u64::MAX), 6 * SAMPLE_RATE);
        assert_eq!((lines[0].start_ms, lines[1].start_ms), (0, 4000));
    }

    #[test]
    fn the_spoken_line_is_the_last_one_that_began() {
        let line = |start_ms| Line {
            start_ms,
            ..Line::default()
        };
        let lines = [line(1000), line(2000), line(2000), line(5000)];
        let at = [0, 1000, 1999, 2000, 9000].map(|at| spoken(&lines, at));
        assert_eq!(at, [None, Some(0), Some(0), Some(2), Some(3)]);
        assert_eq!(spoken(&[], 5), None);
    }

    #[test]
    fn folder_names_are_always_plain() {
        let name = |home, away| folder_name("2027-01-01-2005", Some([home, away]));
        assert_eq!(
            name("Hull City", "Liverpool"),
            "2027-01-01-2005-hull-city-vs-liverpool"
        );
        assert_eq!(
            name("../../etc/passwd\0", "Bayern München & Co."),
            "2027-01-01-2005-etc-passwd-vs-bayern-munchen-co"
        );
        assert_eq!(name("수원 삼성", ""), "2027-01-01-2005-club-vs-club");
        assert!(name(&"x y ".repeat(200), "b").len() < 80);
        assert_eq!(folder_name("t", None), "t-no-match");
    }
}
