//! Finds the names to send with a caption, and checks the Korean that comes back.

use super::names::{LEAST_SIMILAR_WORD, fold, resemblance, words};
use super::roster::{MatchRoster, Person};

/// What can follow a name within the same Korean word.
const ENDINGS: &[&str] = &[
    "",
    "가",
    "이",
    "은",
    "는",
    "을",
    "를",
    "의",
    "에",
    "에게",
    "에게서",
    "에서",
    "께",
    "께서",
    "와",
    "과",
    "랑",
    "이랑",
    "하고",
    "도",
    "만",
    "로",
    "으로",
    "까지",
    "부터",
    "보다",
    "처럼",
    "한테",
    "조차",
    "마저",
    "이나",
    "나",
    "이고",
    "이며",
    "이자",
    "입니다",
    "이었습니다",
    "였습니다",
    "이죠",
    "죠",
    "씨",
];

/// Why a reply cannot be shown.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rejection {
    Empty,
    /// Chinese, Japanese or another script, or English words.
    Foreign,
    /// It names someone who is not in the English.
    WrongName,
}

/// The people named in one caption.
#[derive(Debug, Default)]
pub struct Named<'a> {
    /// The words of the caption, and their Korean spelling.
    pub spellings: Vec<(&'a str, &'a str)>,
    people: Vec<&'a Person>,
    /// The other words with a capital, which can be misheard names.
    unknown: Vec<&'a str>,
}

/// Finds whole names, longest first, so a full name also covers its surname.
pub fn named<'a>(caption: &'a str, roster: &'a MatchRoster) -> Named<'a> {
    let spoken = words(caption);
    let korean = roster.korean_names();
    let mut forms = roster.forms();
    forms.sort_by_key(|form| std::cmp::Reverse(form.text.split_whitespace().count()));
    let mut taken = vec![false; spoken.len()];
    let mut named = Named::default();
    for form in forms {
        let parts: Vec<_> = form.text.split_whitespace().collect();
        if parts.is_empty() {
            continue;
        }
        for start in 0..(spoken.len() + 1).saturating_sub(parts.len()) {
            let place = start..start + parts.len();
            let is_same = spoken[place.clone()]
                .iter()
                .zip(&parts)
                .all(|(word, part)| {
                    let is_capital = |text: &str| text.starts_with(char::is_uppercase);
                    word.folded == fold(part)
                    // “rice” is not Rice, but “Van Dijk” is van Dijk.
                    && (is_capital(&caption[word.at.clone()]) || !is_capital(part))
                });
            if !is_same || taken[place.clone()].contains(&true) {
                continue;
            }
            taken[place.clone()].fill(true);
            named.people.extend(&form.people);
            let heard = &caption[spoken[place.start].at.start..spoken[place.end - 1].at.end];
            if let Some((_, korean)) = korean.iter().find(|(name, _)| *name == form.text)
                && !named.spellings.iter().any(|(other, _)| *other == heard)
            {
                named.spellings.push((heard, korean));
            }
        }
    }
    let unknown = spoken
        .iter()
        .zip(&taken)
        .filter(|(_, is_taken)| !**is_taken);
    let unknown = unknown.map(|(word, _)| &caption[word.at.clone()]);
    named.unknown = unknown
        .filter(|word| word.starts_with(char::is_uppercase))
        .collect();
    named
}

/// The reply on one line, if it can be shown under a caption that names these people.
pub fn checked(
    reply: &str,
    named: &Named,
    roster: Option<&MatchRoster>,
) -> Result<String, Rejection> {
    let reply = reply.split_whitespace().collect::<Vec<_>>().join(" ");
    if !reply.contains(char::is_alphanumeric) {
        return Err(Rejection::Empty);
    }
    let mut lowercase = 0;
    for letter in reply.chars() {
        // “VAR” and “xG” are fine, and “quite” is not.
        lowercase = if letter.is_ascii_lowercase() {
            lowercase + 1
        } else {
            0
        };
        let is_known = letter.is_ascii() || matches!(letter, '가'..='힣');
        if lowercase == 3 || (letter.is_alphabetic() && !is_known) {
            return Err(Rejection::Foreign);
        }
    }
    let is_named = |person: &Person| {
        named
            .people
            .iter()
            .any(|named| std::ptr::eq(*named, person))
    };
    // The model writes “Dan Byrne” as it writes Dan Burn, who is the one meant.
    let is_misheard = |person: &Person| {
        let surname = person.surname.split_whitespace().last().unwrap_or_default();
        let mut heard = named.unknown.iter();
        heard.any(|word| resemblance(word, surname) >= LEAST_SIMILAR_WORD)
    };
    let right: Vec<_> = named
        .people
        .iter()
        .filter_map(|p| p.korean.as_ref())
        .collect();
    let others = roster.into_iter().flat_map(MatchRoster::people);
    let mut others = others.filter(|person| !is_named(person) && !is_misheard(person));
    let wrong = others.any(|person| {
        let korean = person.korean.iter();
        let mut forms = korean.flat_map(|korean| [Some(&korean.full), korean.surname.as_ref()]);
        forms.any(|form| {
            form.is_some_and(|form| {
                // One syllable, such as “우”, is part of many ordinary words.
                form.chars().count() > 1
                    // Someone in the caption has this name as well.
                    && !right.iter().any(|korean| contains(&korean.full, form))
                    && contains(&reply, form)
            })
        })
    });
    if wrong {
        Err(Rejection::WrongName)
    } else {
        Ok(reply)
    }
}

/// Whether a Korean text has this name as whole words, with or without an ending.
fn contains(text: &str, name: &str) -> bool {
    let words: Vec<_> = text
        .split(|letter: char| !letter.is_alphanumeric())
        .filter(|word| !word.is_empty())
        .collect();
    let parts: Vec<_> = name.split_whitespace().collect();
    let Some((last, first)) = parts.split_last() else {
        return false;
    };
    words.windows(parts.len()).any(|place| {
        let ending = place[first.len()].strip_prefix(last);
        place.starts_with(first) && ending.is_some_and(|ending| ENDINGS.contains(&ending))
    })
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use crate::domain::roster::tests::{person, roster};

    pub fn squads() -> MatchRoster {
        let home = vec![
            person("Declan Rice", "ENG", "데클런 라이스"),
            person("Bukayo Saka", "ENG", "부카요 사카"),
            person("Ben White", "ENG", "벤 화이트"),
            person("Virgil van Dijk", "NED", "버질 판 데이크"),
            person("Wu Lei", "CHN", "우 레이"),
            person("No Korean", "ENG", ""),
        ];
        let away = vec![
            person("Joe White", "ENG", "조 화이트"),
            person("Daniel Muñoz", "COL", "다니엘 무뇨스"),
        ];
        MatchRoster::new(roster("Arsenal", home), roster("Everton", away)).unwrap()
    }

    #[test]
    fn only_names_in_the_caption_are_found() {
        let squads = squads();
        for (caption, expected) in [
            (
                "Rice's ball to Saka.",
                vec![("Rice", "라이스"), ("Saka", "사카")],
            ),
            ("They like rice, and ricey football", vec![]),
            // The full name covers the surname.
            ("Declan Rice!", vec![("Declan Rice", "데클런 라이스")]),
            (
                "Declan Rice, Rice again, Rice",
                vec![("Declan Rice", "데클런 라이스"), ("Rice", "라이스")],
            ),
            // The recognizer writes no accents and its own capitals.
            (
                "Munoz and Van Dijk",
                vec![("Van Dijk", "판 데이크"), ("Munoz", "무뇨스")],
            ),
            // Shared by two people, or without a Korean name.
            ("White to Korean", vec![]),
            ("Joe White", vec![("Joe White", "조 화이트")]),
            ("", vec![]),
        ] {
            assert_eq!(named(caption, &squads).spellings, expected, "{caption}");
        }
    }

    #[test]
    fn each_check_rejects_its_own_mistake() {
        let squads = squads();
        let check =
            |caption: &str, reply: &str| checked(reply, &named(caption, &squads), Some(&squads));
        let good = |caption, reply| assert_eq!(check(caption, reply).as_deref(), Ok(reply));
        good("Rice shoots", "라이스가 슛을 합니다.");
        good("VAR check, xG of 2", "VAR 확인 중입니다. xG는 2입니다!");
        good("1-1", "1-1");
        assert_eq!(check("Rice", " 라이스\n\n슛! "), Ok("라이스 슛!".into()));
        for (reply, rejection) in [
            ("", Rejection::Empty),
            (" … !", Rejection::Empty),
            ("杰克슨이 찹니다", Rejection::Foreign),
            ("ゴール 골입니다", Rejection::Foreign),
            ("Гол 골입니다", Rejection::Foreign),
            ("정말 quite 좋습니다", Rejection::Foreign),
            // Saka is not in the caption.
            ("사카가 찹니다", Rejection::WrongName),
            ("부카요 사카입니다.", Rejection::WrongName),
            ("판 데이크의 공", Rejection::WrongName),
        ] {
            assert_eq!(check("Rice shoots", reply), Err(rejection), "{reply}");
        }
    }

    #[test]
    fn a_misheard_name_is_not_a_wrong_one() {
        let squads = squads();
        let check = |caption: &str, reply: &str| {
            checked(reply, &named(caption, &squads), Some(&squads)).is_ok()
        };
        assert!(check("Back for Daniel Munos", "다니엘 무뇨스에게 갑니다"));
        assert!(!check("Back for Daniel Munos", "부카요 사카에게 갑니다"));
        // Rice is Rice, and an ordinary word is not a name.
        assert!(!check("Rice shoots at a soccer goal", "사카가 찹니다"));
    }

    #[test]
    fn ordinary_words_and_shared_names_are_not_wrong_names() {
        let squads = squads();
        let check = |caption: &str, reply: &str| {
            checked(reply, &named(caption, &squads), Some(&squads)).is_ok()
        };
        // “우” is one syllable, and “사카린” only starts like a name.
        assert!(check("Down the right", "우 측면에서 사카린"));
        // Either White may be meant, and both have this surname.
        assert!(check("White shoots", "화이트가 찹니다"));
        assert!(check("Joe White shoots", "화이트가 찹니다"));
        assert!(!check("Joe White shoots", "벤 화이트가 찹니다"));
        assert!(!check("He shoots", "화이트가 찹니다"));
        // Without squads there is nothing to compare with.
        assert!(checked("사카", &Named::default(), None).is_ok());
    }
}
