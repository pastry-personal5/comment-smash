//! The viewer's own corrections: English words to replace, and Korean spellings for translation.

use std::cmp::Reverse;
use std::ops::Range;
use std::sync::Arc;

use serde::{Deserialize, Serialize};

use super::names::{Corrected, Word, words};
use super::roster::{KoreanName, MatchRoster};
use super::translation::{fitting, is_capital, is_foreign, korean_words, places, places_of};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum List {
    /// English as heard to corrected English.
    English,
    /// Corrected English to Korean for the model, or Korean to replace in its translation.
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

pub fn is_hangul(text: &str) -> bool {
    text.contains(|letter| matches!(letter, '가'..='힣'))
}

impl Entry {
    /// Whether it changes exactly these words.
    pub fn is_for(&self, words: &str) -> bool {
        let words = Self {
            heard: words.to_owned(),
            written: String::new(),
        };
        self.parts() == words.parts()
    }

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

    /// Changes the entry at `index`, or adds one. A refused one changes nothing.
    pub fn put(
        &mut self,
        list: List,
        index: Option<usize>,
        heard: &str,
        written: &str,
    ) -> Result<(), Refusal> {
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
        if list == List::Korean && (!is_hangul(&entry.written) || is_foreign(&entry.written)) {
            return Err(Refusal::NotKorean);
        }
        let entries = self.list_mut(list);
        let mut others = entries.iter().enumerate();
        if others.any(|(at, other)| Some(at) != index && other.parts() == parts) {
            return Err(Refusal::Duplicate);
        }
        match index.and_then(|index| entries.get_mut(index)) {
            Some(old) => *old = entry,
            None => entries.push(entry),
        }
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
    /// Korean words, and what to write in the translation in their place.
    replaced: Vec<(String, String)>,
}

impl Rules {
    /// Where the teams disagree, the home team's entry comes first.
    pub fn new(home: &Entries, away: &Entries) -> Self {
        let rules = |list| {
            let entries = home.list(list).iter().chain(away.list(list));
            let entries = entries.filter(|entry| list == List::English || !is_hangul(&entry.heard));
            let rules = entries.map(|entry| Rule {
                parts: entry.parts(),
                written: entry.written.clone(),
            });
            let mut rules: Vec<_> = rules.filter(|rule| !rule.parts.is_empty()).collect();
            rules.sort_by_key(|rule| Reverse(rule.parts.len()));
            rules
        };
        let replaced = home.korean.iter().chain(&away.korean);
        let replaced = replaced.filter(|entry| is_hangul(&entry.heard));
        let replaced = replaced.map(|entry| (entry.heard.clone(), entry.written.clone()));
        let mut replaced: Vec<_> = replaced.collect();
        replaced.sort_by_key(|(heard, _)| {
            Reverse((heard.split_whitespace().count(), heard.chars().count()))
        });
        Self {
            english: rules(List::English),
            korean: rules(List::Korean),
            replaced,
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

    /// Replaces Korean words in a finished translation, each once, and fits their endings.
    pub fn correct_korean(&self, korean: &str) -> Corrected {
        let words = korean_words(korean);
        let mut all: Vec<(Range<usize>, &str)> = Vec::new();
        for (heard, written) in &self.replaced {
            for at in places(korean, &words, heard) {
                if !all
                    .iter()
                    .any(|(other, _)| other.start < at.end && at.start < other.end)
                {
                    all.push((at, written));
                }
            }
        }
        all.sort_by_key(|(at, _)| at.start);
        let mut text = String::new();
        let (mut names, mut from) = (Vec::new(), 0);
        for (at, written) in all {
            text.push_str(&korean[from..at.start]);
            names.push(text.len()..text.len() + written.len());
            text.push_str(written);
            let rest = &korean[at.end..];
            let ending = rest.split(|letter: char| !letter.is_alphanumeric()).next();
            let ending = ending.unwrap_or_default();
            text.push_str(fitting(written, ending));
            from = at.end + ending.len();
        }
        text.push_str(&korean[from..]);
        Corrected {
            text: text.into(),
            names: names.into(),
        }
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
                entries.put(list, None, heard, written).unwrap();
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
        let mut add = |list, heard: &str, written: &str| all.put(list, None, heard, written);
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

    #[test]
    fn korean_words_are_replaced_with_their_endings() {
        let home = entries(
            &[],
            &[
                ("감독", "코치"),
                ("골", "득점"),
                ("감독 교체", "벤치 변화"),
                ("프리킥", "자유축구"),
                ("서울", "잠실"),
                // “도” is an ending, so both fit “수도”.
                ("수", "물"),
                ("수도", "서울"),
                ("Saka", "싸카"),
            ],
        );
        let away = entries(&[], &[("감독", "사령탑"), ("코치", "감독")]);
        let rules = Rules::new(&home, &away);
        for (korean, expected) in [
            ("감독이 웃습니다.", "[코치]가 웃습니다."),
            ("감독은, 감독을! 감독과", "[코치]는, [코치]를! [코치]와"),
            ("감독으로 감독이나 감독의", "[코치]로 [코치]나 [코치]의"),
            ("감독입니다", "[코치]입니다"),
            ("감독이었습니다", "[코치]였습니다"),
            ("멋진 골", "멋진 [득점]"),
            ("서울로 갑니다", "[잠실]로 갑니다"),
            ("수도는 수를", "[서울]은 [물]을"),
            // Each word once, and the longest entry first.
            ("코치가 감독 교체를", "[감독]이 [벤치 변화]를"),
            // Parts of longer words stay.
            ("감독님, 골키퍼, 명감독", "감독님, 골키퍼, 명감독"),
            // For the model only.
            ("사카가 Saka", "사카가 Saka"),
            ("", ""),
        ] {
            let corrected = rules.correct_korean(korean);
            let mut shown = corrected.text.to_string();
            for at in corrected.names.iter().rev() {
                shown.insert(at.end, ']');
                shown.insert(at.start, '[');
            }
            assert_eq!(shown, expected);
        }
        assert!(rules.spellings("감독 Saka").len() == 1);
    }

    #[test]
    fn an_entry_changes_in_place() {
        let mut all = entries(&[("Sacker", "Saka"), ("Burn", "Byrne")], &[]);
        let change = |all: &mut Entries, heard| all.put(List::English, Some(0), heard, "Saka");
        assert_eq!(change(&mut all, "Saker"), Ok(()));
        assert_eq!(
            change(&mut all, "burn"),
            Ok(()),
            "not the same as with a capital"
        );
        assert_eq!(change(&mut all, "Burn"), Err(Refusal::Duplicate));
        assert_eq!(change(&mut all, "burn"), Ok(()), "its own words");
        assert_eq!(all.english[0].heard, "burn");
        assert!(all.english[0].is_for("burn") && !all.english[0].is_for("Burn"));
    }
}
