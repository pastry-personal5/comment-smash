//! The viewer's own corrections: English words to replace, and Korean spellings for translation.

use std::cmp::Reverse;
use std::ops::Range;
use std::sync::Arc;

use serde::{Deserialize, Serialize};

use super::names::{Corrected, Word, words};
use super::roster::{KoreanName, MatchRoster};
use super::translation::{is_capital, is_foreign, places_of};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum List {
    /// English as heard to corrected English.
    English,
    /// Corrected English to Korean.
    Korean,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Entry {
    pub heard: String,
    pub written: String,
}

/// The entries of one team.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Entries {
    #[serde(default)]
    pub english: Vec<Entry>,
    #[serde(default)]
    pub korean: Vec<Entry>,
}

/// Why an entry cannot be added.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refusal {
    Empty,
    Duplicate,
    /// Both sides are the same.
    NoChange,
    /// The Korean side has no Hangul, or something else that a translation cannot hold.
    NotKorean,
}

impl Entry {
    /// What it looks for: each folded word, and whether only a word with a capital fits.
    fn parts(&self) -> Vec<(String, bool)> {
        let parts = words(&self.heard).into_iter();
        parts
            .map(|word| (word.folded, is_capital(&self.heard[word.at])))
            .collect()
    }
}

impl Entries {
    pub fn list(&self, list: List) -> &Vec<Entry> {
        match list {
            List::English => &self.english,
            List::Korean => &self.korean,
        }
    }

    pub fn list_mut(&mut self, list: List) -> &mut Vec<Entry> {
        match list {
            List::English => &mut self.english,
            List::Korean => &mut self.korean,
        }
    }

    pub fn add(&mut self, list: List, heard: &str, written: &str) -> Result<(), Refusal> {
        let tidy = |text: &str| text.split_whitespace().collect::<Vec<_>>().join(" ");
        let entry = Entry {
            heard: tidy(heard),
            written: tidy(written),
        };
        let parts = entry.parts();
        if parts.is_empty() || !entry.written.contains(char::is_alphanumeric) {
            return Err(Refusal::Empty);
        }
        if entry.heard == entry.written {
            return Err(Refusal::NoChange);
        }
        let is_hangul = |letter| matches!(letter, '가'..='힣');
        if list == List::Korean
            && (!entry.written.contains(is_hangul) || is_foreign(&entry.written))
        {
            return Err(Refusal::NotKorean);
        }
        let entries = self.list_mut(list);
        if entries.iter().any(|other| other.parts() == parts) {
            return Err(Refusal::Duplicate);
        }
        entries.push(entry);
        Ok(())
    }

    /// Whether both teams change the same words, but not to the same ones.
    pub fn disagree(&self, list: List, entry: &Entry) -> bool {
        let parts = entry.parts();
        let mut others = self.list(list).iter();
        others.any(|other| other.parts() == parts && other.written != entry.written)
    }
}

#[derive(Debug)]
struct Rule {
    parts: Vec<(String, bool)>,
    written: String,
}

/// The entries of both teams, ready to be used in one session.
#[derive(Debug, Default)]
pub struct Rules {
    english: Vec<Rule>,
    korean: Vec<Rule>,
}

impl Rules {
    /// Where the teams disagree, the home team's entry comes first.
    pub fn new(home: &Entries, away: &Entries) -> Self {
        let rules = |list| {
            let entries = home.list(list).iter().chain(away.list(list));
            let rules = entries.map(|entry| Rule {
                parts: entry.parts(),
                written: entry.written.clone(),
            });
            let mut rules: Vec<_> = rules.filter(|rule| !rule.parts.is_empty()).collect();
            rules.sort_by_key(|rule| Reverse(rule.parts.len()));
            rules
        };
        Self {
            english: rules(List::English),
            korean: rules(List::Korean),
        }
    }

    pub fn corrects_english(&self) -> bool {
        !self.english.is_empty()
    }

    /// Replaces each word once, so that entries never run into each other. `None` if nothing
    /// changes.
    pub fn correct(&self, caption: &str) -> Option<Corrected> {
        let mut text = String::new();
        let (mut names, mut from) = (Vec::new(), 0);
        for (at, written) in found(&self.english, caption) {
            if caption[at.clone()] == *written {
                continue;
            }
            text.push_str(&caption[from..at.start]);
            names.push(text.len()..text.len() + written.len());
            text.push_str(written);
            from = at.end;
        }
        text.push_str(&caption[from..]);
        (!names.is_empty()).then(|| Corrected {
            text: text.into(),
            names: names.into(),
        })
    }

    /// Places in a caption, and their Korean spelling.
    pub fn spellings(&self, caption: &str) -> Vec<(Range<usize>, &str)> {
        found(&self.korean, caption)
    }

    /// Gives the players of the match the viewer's Korean spelling of their names, so that
    /// everything that looks for Korean names uses it.
    pub fn respell(&self, mut roster: MatchRoster) -> MatchRoster {
        // The first rule wins, so it comes last.
        for rule in self.korean.iter().rev() {
            let is_it = |name: &str| {
                let spoken = words(name);
                spoken.len() == rule.parts.len()
                    && !places_of(name, &spoken, &rule.parts).is_empty()
            };
            let people = roster.clubs.iter_mut().flat_map(|club| &mut club.people);
            let mut named: Vec<_> = people
                .filter(|person| is_it(&person.name) || is_it(&person.surname))
                .collect();
            // A shared surname does not tell who it is.
            let [person] = &mut named[..] else {
                continue;
            };
            let (is_full, is_surname) = (is_it(&person.name), is_it(&person.surname));
            let korean = person.korean.get_or_insert_with(|| KoreanName {
                title: String::new(),
                link: String::new(),
                full: rule.written.clone(),
                surname: None,
            });
            if is_full {
                korean.full.clone_from(&rule.written);
            }
            if is_surname {
                korean.surname = Some(rule.written.clone());
            }
        }
        roster
    }
}

/// Where the rules apply, in the order of the caption. No two places share a word.
fn found<'a>(rules: &'a [Rule], caption: &str) -> Vec<(Range<usize>, &'a str)> {
    if rules.is_empty() {
        return Vec::new();
    }
    let spoken = words(caption);
    let mut taken = vec![false; spoken.len()];
    let mut all = Vec::new();
    for rule in rules {
        for place in places_of(caption, &spoken, &rule.parts) {
            if !taken[place.clone()].contains(&true) {
                taken[place.clone()].fill(true);
                all.push((bytes(&spoken, place), &*rule.written));
            }
        }
    }
    all.sort_by_key(|(at, _)| at.start);
    all
}

fn bytes(spoken: &[Word], place: Range<usize>) -> Range<usize> {
    spoken[place.start].at.start..spoken[place.end - 1].at.end
}

/// The English of a caption after the viewer's corrections.
pub fn text_of<'a>(text: &'a Arc<str>, fix: Option<&'a Corrected>) -> &'a Arc<str> {
    fix.map_or(text, |fix| &fix.text)
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use crate::domain::translation::tests::squads;

    pub fn entries(english: &[(&str, &str)], korean: &[(&str, &str)]) -> Entries {
        let mut entries = Entries::default();
        for (list, pairs) in [(List::English, english), (List::Korean, korean)] {
            for (heard, written) in pairs {
                entries.add(list, heard, written).unwrap();
            }
        }
        entries
    }

    fn correct(english: &[(&str, &str)], caption: &str) -> String {
        let rules = Rules::new(&entries(english, &[]), &Entries::default());
        let Some(corrected) = rules.correct(caption) else {
            return caption.to_owned();
        };
        for at in corrected.names.iter() {
            let written = &corrected.text[at.clone()];
            assert!(english.iter().any(|(_, other)| *other == written));
        }
        corrected.text.to_string()
    }

    #[test]
    fn entries_replace_whole_words_once() {
        for (english, caption, expected) in [
            (
                &[("Sacker", "Saka")][..],
                "Sacker's in. Sackers!",
                "Saka's in. Sackers!",
            ),
            // A capital in the entry needs one in the caption.
            (&[("Rice", "Reiss")], "Rice likes rice", "Reiss likes rice"),
            (&[("rice", "Rice")], "RICE and rice,", "Rice and Rice,"),
            (
                &[("Erdegard", "Ødegaard")],
                "Érdegard, now",
                "Ødegaard, now",
            ),
            // The longest one first, and never twice.
            (
                &[("Sack", "Saka"), ("Sack a", "Saka"), ("Saka", "Sack")],
                "Sack a shot, Saka, Sack",
                "Saka shot, Sack, Saka",
            ),
            (&[("Sacker", "Saka")], "", ""),
            (&[("saka", "Saka")], "Saka", "Saka"),
        ] {
            assert_eq!(correct(english, caption), expected);
        }
    }

    #[test]
    fn useless_entries_are_refused() {
        let mut all = Entries::default();
        let mut add = |list, heard: &str, written: &str| all.add(list, heard, written);
        use List::*;
        assert_eq!(add(English, "  Sacker ", "Saka"), Ok(()));
        assert_eq!(
            add(English, "sacker", "Saka"),
            Ok(()),
            "also without a capital"
        );
        for (list, heard, written, refusal) in [
            (English, "Sacker", "Sako", Refusal::Duplicate),
            (English, " ", "Saka", Refusal::Empty),
            (English, "...", "Saka", Refusal::Empty),
            (English, "Saka", " ", Refusal::Empty),
            (English, "Saka", " Saka", Refusal::NoChange),
            (Korean, "Saka", "Saka", Refusal::NoChange),
            (Korean, "Saka", "Sacca", Refusal::NotKorean),
            (Korean, "Saka", "沙卡", Refusal::NotKorean),
            (Korean, "Saka", "사카 Bukayo", Refusal::NotKorean),
            // The first syllable can split while typing.
            (Korean, "Saka", "ㅅㅏ카", Refusal::NotKorean),
        ] {
            assert_eq!(add(list, heard, written), Err(refusal), "{heard} {written}");
        }
        assert_eq!(add(Korean, "Saka", "사카"), Ok(()));
        assert_eq!(all.english[0].heard, "Sacker");
        assert_eq!((all.english.len(), all.korean.len()), (2, 1));
    }

    #[test]
    fn the_home_team_wins_where_both_disagree() {
        let home = entries(&[("Sacker", "Saka")], &[]);
        let away = entries(&[("Sacker", "Zaha"), ("Burn", "Byrne")], &[]);
        let rules = Rules::new(&home, &away);
        let corrected = rules.correct("Sacker to Burn").unwrap();
        assert_eq!(&*corrected.text, "Saka to Byrne");
        assert!(home.disagree(List::English, &away.english[0]));
        assert!(!home.disagree(List::English, &away.english[1]));
        assert!(!home.disagree(List::Korean, &away.english[0]));
    }

    #[test]
    fn players_take_the_korean_spelling_of_the_viewer() {
        // Ben White or Joe White.
        let home = entries(
            &[],
            &[
                ("Saka", "싸카"),
                ("White", "와이트"),
                ("Ben White", "벤 와이트"),
            ],
        );
        let away = entries(&[], &[("Saka", "자카")]);
        let roster = Rules::new(&home, &away).respell(squads());
        let names = roster.korean_names();
        let spelled = |name| names.iter().find(|(n, _)| *n == name).map(|(_, k)| *k);
        assert_eq!(spelled("Saka"), Some("싸카"));
        assert_eq!(
            spelled("Bukayo Saka"),
            squads()
                .korean_names()
                .iter()
                .find(|(n, _)| *n == "Bukayo Saka")
                .map(|(_, k)| *k)
        );
        assert_eq!(spelled("Ben White"), Some("벤 와이트"));
        assert_eq!(spelled("White"), None);
    }
}
