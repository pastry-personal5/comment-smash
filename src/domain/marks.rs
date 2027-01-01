//! Finds what the Vivid caption style colors: the people of the match, and big moments.

use std::ops::Range;

use super::names::{fold, words};
use super::roster::{MatchRoster, Person};
use super::translation::{SpokenForm, korean_words, places, spoken_forms, spoken_names};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Home,
    Away,
    /// A name that people of both clubs share.
    Shared,
    Moment,
}

/// A part of a caption, in bytes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mark {
    pub at: Range<usize>,
    pub kind: Kind,
}

/// Folded, so “free-kick” is “freekick”. Only for display, so the terms sent to Hy-MT3 stay apart.
const MOMENTS: &[&[&str]] = &[
    &["goal"],
    &["goals"],
    &["penalty"],
    &["penalties"],
    &["free", "kick"],
    &["free", "kicks"],
    &["freekick"],
    &["freekicks"],
    &["corner"],
    &["corners"],
    &["offside"],
    &["red", "card"],
    &["red", "cards"],
    &["yellow", "card"],
    &["yellow", "cards"],
    &["var"],
    &["save"],
    &["saves"],
    &["saved"],
];

/// Words that stop being a big moment before one of these, such as a goal kick.
const ORDINARY: &[(&str, &[&str])] = &[
    ("goal", &["kick", "kicks", "line", "area", "difference"]),
    ("penalty", &["area", "areas", "box"]),
    ("골", &["킥", "라인", "에어리어", "포스트"]),
    ("페널티", &["지역", "구역", "박스", "에어리어"]),
];

const KOREAN_MOMENTS: &[&str] = &[
    "골",
    "득점",
    "페널티킥",
    "페널티 킥",
    "페널티",
    "프리킥",
    "프리 킥",
    "코너킥",
    "코너 킥",
    "오프사이드",
    "레드카드",
    "레드 카드",
    "퇴장",
    "옐로카드",
    "옐로 카드",
    "VAR",
    "선방",
    "세이브",
];

/// The names of a match, ready to be looked for in many captions.
pub struct Finder<'a> {
    /// The people of home and away.
    clubs: [&'a [Person]; 2],
    forms: Vec<SpokenForm<'a>>,
    /// Longest first.
    korean: Vec<(&'a str, Kind)>,
}

impl<'a> Finder<'a> {
    /// Without a roster, only big moments are found.
    pub fn new(roster: Option<&'a MatchRoster>) -> Self {
        let mut korean: Vec<(&str, Kind)> = Vec::new();
        let clubs = roster.map_or([&[][..]; 2], |roster| {
            roster.clubs.each_ref().map(|club| &club.people[..])
        });
        let [home, away] = clubs;
        for (people, others, kind) in [(home, away, Kind::Home), (away, home, Kind::Away)] {
            for person in people {
                let Some(name) = &person.korean else {
                    continue;
                };
                // The other one may have no known Korean spelling.
                let is_shared = has_name(others, &fold(&person.surname));
                let of_surname = if is_shared { Kind::Shared } else { kind };
                let surname = name.surname.as_ref().map(|name| (name, of_surname));
                let names = [Some((&name.full, kind)), surname].into_iter().flatten();
                // One syllable, such as “우”, is part of many ordinary words.
                for (name, kind) in names.filter(|(name, _)| name.chars().count() > 1) {
                    match korean.iter_mut().find(|(other, _)| other == name) {
                        Some((_, other)) if *other != kind => *other = Kind::Shared,
                        Some(_) => {}
                        None => korean.push((name, kind)),
                    }
                }
            }
        }
        korean.sort_by_key(|(name, _)| std::cmp::Reverse(name.len()));
        Self {
            clubs,
            forms: roster.map(spoken_forms).unwrap_or_default(),
            korean,
        }
    }

    pub fn english(&self, caption: &str) -> Vec<Mark> {
        let spoken = words(caption);
        let at = |place: Range<usize>| spoken[place.start].at.start..spoken[place.end - 1].at.end;
        let mut marks = Vec::new();
        for (place, form) in spoken_names(caption, &spoken, &self.forms) {
            // Not by `form.people`, because “Gómez” and “Gomez” are two forms.
            let name = fold(form.text);
            let kind = match self.clubs.map(|people| has_name(people, &name)) {
                [true, true] => Kind::Shared,
                [true, false] => Kind::Home,
                _ => Kind::Away,
            };
            add(&mut marks, at(place), kind);
        }
        for moment in MOMENTS {
            for start in 0..(spoken.len() + 1).saturating_sub(moment.len()) {
                let place = start..start + moment.len();
                let mut pairs = spoken[place.clone()].iter().zip(*moment);
                if pairs.all(|(word, part)| word.folded == *part)
                    && !is_ordinary(moment[0], caption, at(place.clone()).end)
                {
                    add(&mut marks, at(place), Kind::Moment);
                }
            }
        }
        marks.sort_by_key(|mark| mark.at.start);
        marks
    }

    pub fn korean(&self, caption: &str) -> Vec<Mark> {
        let words = korean_words(caption);
        let mut marks = Vec::new();
        let moments = KOREAN_MOMENTS.iter().map(|moment| (*moment, Kind::Moment));
        for (name, kind) in self.korean.iter().copied().chain(moments) {
            for at in places(caption, &words, name) {
                if kind == Kind::Moment && is_ordinary(name, caption, at.end) {
                    continue;
                }
                add(&mut marks, at, kind);
            }
        }
        marks.sort_by_key(|mark| mark.at.start);
        marks
    }
}

/// Whether one of these people has this folded name or surname.
fn has_name(people: &[Person], folded: &str) -> bool {
    let mut names = people.iter().flat_map(|p| [&p.name, &p.surname]);
    names.any(|name| fold(name) == folded)
}

/// Whether the word after this one, which ends at `end`, makes it something else.
fn is_ordinary(moment: &str, caption: &str, end: usize) -> bool {
    let Some((_, after)) = ORDINARY.iter().find(|(word, _)| *word == moment) else {
        return false;
    };
    let next = caption[end..].strip_prefix(' ').unwrap_or_default();
    let next = next.split(|letter: char| !letter.is_alphanumeric()).next();
    // A Korean word can have an ending.
    next.is_some_and(|next| {
        let next = next.to_lowercase();
        after.iter().any(|word| match word.is_ascii() {
            true => next == *word,
            false => next.starts_with(word),
        })
    })
}

/// The first of two that overlap stays.
fn add(marks: &mut Vec<Mark>, at: Range<usize>, kind: Kind) {
    let overlaps = |mark: &Mark| mark.at.start < at.end && at.start < mark.at.end;
    if !marks.iter().any(overlaps) {
        marks.push(Mark { at, kind });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::translation::tests::squads;

    fn shown<'a>(caption: &'a str, marks: &[Mark]) -> Vec<(&'a str, Kind)> {
        let part = |mark: &Mark| (&caption[mark.at.clone()], mark.kind);
        marks.iter().map(part).collect()
    }

    #[test]
    fn names_and_big_moments_are_found_in_english() {
        use Kind::*;
        let squads = squads();
        let finder = Finder::new(Some(&squads));
        for (caption, expected) in [
            (
                "Saka's penalty! Munoz saves.",
                vec![
                    ("Saka", Home),
                    ("penalty", Moment),
                    ("Munoz", Away),
                    ("saves", Moment),
                ],
            ),
            (
                "Declan Rice, a free-kick",
                vec![("Declan Rice", Home), ("free-kick", Moment)],
            ),
            // Ben White or Joe White.
            (
                "White, then Joe White",
                vec![("White", Shared), ("Joe White", Away)],
            ),
            ("They like rice, says the goalkeeper", vec![]),
            ("A goal kick, off the goal line.", vec![]),
            ("Goal! Kick off again", vec![("Goal", Moment)]),
            ("Into the penalty area. Penalty!", vec![("Penalty", Moment)]),
            ("", vec![]),
        ] {
            assert_eq!(shown(caption, &finder.english(caption)), expected);
        }
    }

    #[test]
    fn korean_names_are_found_without_their_endings() {
        use Kind::*;
        let squads = squads();
        let finder = Finder::new(Some(&squads));
        for (caption, expected) in [
            (
                "사카가 프리킥을 찹니다. 골!",
                vec![("사카", Home), ("프리킥", Moment), ("골", Moment)],
            ),
            (
                "다니엘 무뇨스의 선방입니다",
                vec![("다니엘 무뇨스", Away), ("선방", Moment)],
            ),
            (
                "화이트에게 레드 카드",
                vec![("화이트", Shared), ("레드 카드", Moment)],
            ),
            ("우 골키퍼, 골대 앞", vec![]),
            ("골 킥입니다. 골 라인을 넘어 골!", vec![("골", Moment)]),
            ("페널티 지역에서 페널티 킥", vec![("페널티 킥", Moment)]),
        ] {
            assert_eq!(shown(caption, &finder.korean(caption)), expected);
        }
    }

    #[test]
    fn a_shared_surname_needs_no_accents_and_no_korean() {
        use crate::domain::roster::tests::{person, roster};
        let squads = MatchRoster::new(
            roster(
                "Arsenal",
                vec![person("Diego Gómez", "PAR", "디에고 고메스")],
            ),
            roster("Everton", vec![person("Joe Gomez", "ENG", "")]),
        );
        let finder = Finder::new(squads.as_ref());
        let caption = "Gomez, and Joe Gomez";
        assert_eq!(
            shown(caption, &finder.english(caption)),
            [("Gomez", Kind::Shared), ("Joe Gomez", Kind::Away)]
        );
        let caption = "고메스, 디에고 고메스";
        assert_eq!(
            shown(caption, &finder.korean(caption)),
            [("고메스", Kind::Shared), ("디에고 고메스", Kind::Home)]
        );
    }

    #[test]
    fn big_moments_need_no_squads() {
        let marks = Finder::new(None).english("Saka scores a goal");
        assert_eq!(
            shown("Saka scores a goal", &marks),
            [("goal", Kind::Moment)]
        );
    }
}
