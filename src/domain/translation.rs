//! Finds the names to send with a caption, and checks the Korean that comes back.

use std::ops::Range;

use super::names::{LEAST_SIMILAR_WORD, Word, fold, resemblance, words};
use super::roster::{Form, MatchRoster, Person};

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

/// Football phrases that Hy-MT3 got wrong in P1-M46, with the Korean to send. Those it knows are
/// left out, because a needless one can make the sentence worse.
const TERMS: &[(&str, &str)] = &[
    ("swings it in", "크로스를 올립니다"),
    ("swing it in", "크로스를 올립니다"),
    ("swung in", "크로스로 올라온"),
    ("whips it in", "강한 크로스를 올립니다"),
    ("whipped in", "강하게 올라온"),
    ("cuts it back", "컷백을 내줍니다"),
    ("cutback", "컷백"),
    ("long ball", "롱볼"),
    ("through ball", "스루패스"),
    ("the flick on", "머리로 살짝 넘겨주는 패스"),
    ("flicked on", "머리로 살짝 넘겨준"),
    ("flicks it on", "머리로 살짝 넘겨줍니다"),
    ("curl", "감아차기"),
    ("far post", "먼 쪽 골대"),
    ("back post", "먼 쪽 골대"),
    ("near post", "가까운 쪽 골대"),
    ("against the bar", "크로스바를 맞았습니다"),
    ("off the bar", "크로스바를 맞고 나옵니다"),
    ("against the post", "골대를 맞았습니다"),
    ("off the post", "골대를 맞고 나옵니다"),
    ("punches clear", "펀칭으로 걷어냅니다"),
    ("punches it clear", "펀칭으로 걷어냅니다"),
    ("punched clear", "펀칭으로 걷어냈습니다"),
    ("to beat", "앞에 제쳐야 할 상대"),
    ("give it away", "공을 빼앗깁니다"),
    ("gives it away", "공을 빼앗깁니다"),
    ("given it away", "공을 빼앗겼습니다"),
    ("gave it away", "공을 빼앗겼습니다"),
    ("chance had gone", "기회가 날아갔습니다"),
    ("chance has gone", "기회가 날아갔습니다"),
    (
        "told to come off",
        "경기장 밖으로 나가라는 지시를 받았습니다",
    ),
    ("tails are up", "기세가 올랐습니다"),
    ("never know when they're beaten", "포기할 줄 모릅니다"),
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
    /// The caption is a name and nothing else, such as “Mac Allister.”
    is_only_name: bool,
    /// The Korean of the viewer's entries, which is right even if it names someone.
    own: Vec<&'a str>,
}

impl<'a> Named<'a> {
    /// Adds the viewer's spellings of places in the caption, which replace the others.
    pub fn add_own(&mut self, caption: &'a str, own: Vec<(Range<usize>, &'a str)>) {
        for (at, korean) in own {
            let heard = &caption[at.clone()];
            // Every spelling is a slice of the caption.
            let place = |part: &str| {
                let start = part.as_ptr() as usize - caption.as_ptr() as usize;
                start..start + part.len()
            };
            let holds = |a: &Range<usize>, b: &Range<usize>| a.start <= b.start && b.end <= a.end;
            self.own.push(korean);
            let mut others = self.spellings.iter().map(|(part, _)| place(part));
            // “Bukayo Saka” has its own spelling, whatever “Saka” is.
            if others.any(|other| other != at && holds(&other, &at)) {
                continue;
            }
            self.spellings.retain(|(part, _)| {
                let other = place(part);
                *part != heard && (other.end <= at.start || at.end <= other.start)
            });
            self.spellings.push((heard, korean));
        }
    }
}

/// The football terms in a caption, and their Korean.
pub fn terms<'a>(caption: &str) -> impl Iterator<Item = (&'a str, &'a str)> {
    let words = caption.split_whitespace();
    let words = words.map(|word| word.trim_matches(|c: char| !c.is_alphanumeric()));
    let spaced = words.collect::<Vec<_>>().join(" ").to_lowercase();
    let spaced = format!(" {} ", spaced.replace('’', "'"));
    let terms = TERMS.iter().copied();
    terms.filter(move |(english, _)| spaced.contains(&format!(" {english} ")))
}

/// A way to say a name, ready to be looked for in many captions.
pub struct SpokenForm<'a> {
    pub form: Form<'a>,
    /// Each word, folded, and whether it is written with a capital.
    parts: Vec<(String, bool)>,
}

pub fn is_capital(text: &str) -> bool {
    text.starts_with(char::is_uppercase)
}

/// Every name of a roster, longest first, so a full name also covers its surname.
pub fn spoken_forms(roster: &MatchRoster) -> Vec<SpokenForm<'_>> {
    let mut forms: Vec<_> = roster
        .forms()
        .into_iter()
        .map(|form| {
            let parts = form.text.split_whitespace();
            let parts = parts.map(|part| (fold(part), is_capital(part))).collect();
            SpokenForm { form, parts }
        })
        .collect();
    forms.sort_by_key(|form| std::cmp::Reverse(form.parts.len()));
    forms
}

/// Finds whole names, and the places of their words in `spoken`, the words of the caption.
pub fn spoken_names<'f, 'a>(
    caption: &str,
    spoken: &[Word],
    forms: &'f [SpokenForm<'a>],
) -> Vec<(Range<usize>, &'f Form<'a>)> {
    let mut taken = vec![false; spoken.len()];
    let mut found = Vec::new();
    for SpokenForm { form, parts } in forms {
        for place in places_of(caption, spoken, parts) {
            if !taken[place.clone()].contains(&true) {
                taken[place.clone()].fill(true);
                found.push((place, form));
            }
        }
    }
    found
}

/// Where these folded words are in `spoken`. Each says whether it needs a capital.
pub fn places_of(caption: &str, spoken: &[Word], parts: &[(String, bool)]) -> Vec<Range<usize>> {
    if parts.is_empty() {
        return Vec::new();
    }
    let places = spoken.windows(parts.len()).enumerate();
    places
        .filter(|(_, place)| {
            let mut pairs = place.iter().zip(parts);
            pairs.all(|(word, (part, has_capital))| {
                word.folded == *part
                    // “rice” is not Rice, but “Van Dijk” is van Dijk.
                    && (is_capital(&caption[word.at.clone()]) || !has_capital)
            })
        })
        .map(|(start, _)| start..start + parts.len())
        .collect()
}

/// The names in one caption.
pub fn named<'a>(caption: &'a str, roster: &'a MatchRoster) -> Named<'a> {
    let spoken = words(caption);
    let korean = roster.korean_names();
    let mut taken = vec![false; spoken.len()];
    let mut named = Named::default();
    for (place, form) in spoken_names(caption, &spoken, &spoken_forms(roster)) {
        taken[place.clone()].fill(true);
        named.people.extend(&form.people);
        let heard = &caption[spoken[place.start].at.start..spoken[place.end - 1].at.end];
        if let Some((_, korean)) = korean.iter().find(|(name, _)| *name == form.text)
            && !named.spellings.iter().any(|(other, _)| *other == heard)
        {
            named.spellings.push((heard, korean));
        }
    }
    let mut said = spoken.iter().map(|word| &caption[word.at.clone()]);
    named.is_only_name =
        (1..=3).contains(&spoken.len()) && said.all(|word| word.starts_with(char::is_uppercase));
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
    if is_foreign(&reply) {
        return Err(Rejection::Foreign);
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
                    && !named.own.iter().any(|korean| contains(korean, form))
                    && contains(&reply, form)
            })
        })
    });
    if wrong {
        return Err(Rejection::WrongName);
    }
    // The model turns “Saka.” into “This is Saka.”, whatever the prompt says.
    let text = reply.trim_end_matches(['.', '!']);
    let name = text.strip_suffix("입니다").filter(|_| named.is_only_name);
    Ok(match name {
        Some(name) if !name.is_empty() => format!("{name}{}", &reply[text.len()..]),
        _ => reply,
    })
}

/// Whether a Korean text holds another script, or English words.
pub fn is_foreign(text: &str) -> bool {
    let mut lowercase = 0;
    text.chars().any(|letter| {
        // “VAR” and “xG” are fine, and “quite” is not.
        lowercase = if letter.is_ascii_lowercase() {
            lowercase + 1
        } else {
            0
        };
        let is_known = letter.is_ascii() || matches!(letter, '가'..='힣');
        lowercase == 3 || (letter.is_alphabetic() && !is_known)
    })
}

/// Whether a Korean text has this name as whole words, with or without an ending.
fn contains(text: &str, name: &str) -> bool {
    !places(text, &korean_words(text), name).is_empty()
}

/// Endings that depend on the sound before them: after a consonant, and after a vowel.
const FITTING: [(&str, &str); 9] = [
    ("이", "가"),
    ("은", "는"),
    ("을", "를"),
    ("과", "와"),
    ("으로", "로"),
    ("이랑", "랑"),
    ("이나", "나"),
    ("이었습니다", "였습니다"),
    ("이죠", "죠"),
];

/// This ending as it has to be after `word`.
pub fn fitting<'a>(word: &str, ending: &'a str) -> &'a str {
    let pair = FITTING.iter().find(|(c, v)| [*c, *v].contains(&ending));
    let (Some((consonant, vowel)), Some(last @ '가'..='힣')) = (pair, word.chars().last()) else {
        return ending;
    };
    const RIEUL: u32 = 8;
    match (last as u32 - '가' as u32) % 28 {
        0 => vowel,
        RIEUL if *vowel == "로" => vowel,
        _ => consonant,
    }
}

/// Where the words of a text are, in bytes.
pub fn korean_words(text: &str) -> Vec<Range<usize>> {
    text.split(|letter: char| !letter.is_alphanumeric())
        .filter(|word| !word.is_empty())
        .map(|word| {
            // `word` is a slice of `text`.
            let start = word.as_ptr() as usize - text.as_ptr() as usize;
            start..start + word.len()
        })
        .collect()
}

/// Where a Korean text has these words, without an ending that follows them.
pub fn places(text: &str, words: &[Range<usize>], name: &str) -> Vec<Range<usize>> {
    let parts: Vec<_> = name.split_whitespace().collect();
    let Some((last, first)) = parts.split_last() else {
        return Vec::new();
    };
    let places = words.windows(parts.len()).filter(|place| {
        let mut before = place.iter().zip(first);
        let ending = text[place[first.len()].clone()].strip_prefix(last);
        before.all(|(word, part)| text[word.clone()] == **part)
            && ending.is_some_and(|ending| ENDINGS.contains(&ending))
    });
    places
        .map(|place| place[0].start..place[first.len()].start + last.len())
        .collect()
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
    fn only_the_football_terms_in_the_caption_are_found() {
        let found = |caption| terms(caption).map(|(term, _)| term).collect::<Vec<_>>();
        assert_eq!(
            found("Thomas swings it in, near post!"),
            ["swings it in", "near post"]
        );
        assert_eq!(
            found("They never know when they’re beaten."),
            ["never know when they're beaten"]
        );
        assert!(found("The curling ball is off the poster").is_empty());
    }

    #[test]
    fn a_caption_that_is_only_a_name_stays_one() {
        let squads = squads();
        let check = |caption: &str, reply: &str| {
            checked(reply, &named(caption, &squads), Some(&squads)).unwrap()
        };
        assert_eq!(check("Saka.", "사카입니다."), "사카.");
        // Also a name that is on no list.
        assert_eq!(check("Isaac!", "아이작입니다!"), "아이작!");
        assert_eq!(check("This is Saka.", "사카입니다."), "사카입니다.");
        assert_eq!(check("Saka", "입니다"), "입니다");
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
