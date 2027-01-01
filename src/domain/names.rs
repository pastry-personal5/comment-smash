//! Decides which name changes proposed by a model can be trusted.
//!
//! Text alone cannot prove what was said, so a change is accepted only if the words sound like the
//! name and nothing speaks against it. Otherwise the original words stay.

use std::ops::Range;
use std::sync::Arc;

use serde::Deserialize;

use super::roster::MatchRoster;

/// How closely words must resemble the name that replaces them, from 0 to 1.
const LEAST_SIMILAR: f32 = 0.6;
/// The same for a single word, which says less about whose name it is.
pub const LEAST_SIMILAR_WORD: f32 = 0.68;
/// The most words that one name is misheard as.
const MOST_WORDS: usize = 4;
/// Words that say what happened. Changing them could change the score or the action.
const PROTECTED: &[&str] = &[
    "no", "not", "never", "nobody", "nothing", "none", "nil", "one", "two", "three", "four",
    "five", "six", "seven", "eight", "nine", "ten", "goal", "goals", "own", "penalty", "corner",
    "offside", "onside", "foul", "handball", "card", "red", "yellow", "save", "saves", "saved",
    "shot", "shoots", "scores", "scored", "header", "heads", "misses", "missed", "crosses",
    "passes", "tackles", "blocks",
];

/// What the model proposes: words of the caption, and the name they stand for.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Fix {
    pub heard: String,
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Corrected {
    pub text: Arc<str>,
    /// Where the changed names are in `text`, in bytes.
    pub names: Arc<[Range<usize>]>,
}

/// A word of the caption without the punctuation around it or a final “'s”.
pub struct Word {
    pub at: Range<usize>,
    pub folded: String,
}

pub fn words(text: &str) -> Vec<Word> {
    let mut words = Vec::new();
    for part in text.split_whitespace() {
        let mark = |letter: char| !letter.is_alphanumeric();
        let bare = part.trim_start_matches(mark);
        // `bare` is a slice of `text`.
        let start = bare.as_ptr() as usize - text.as_ptr() as usize;
        let bare = bare.trim_end_matches(mark);
        let owner = bare.strip_suffix("'s").or(bare.strip_suffix("’s"));
        let bare = owner.unwrap_or(bare);
        if !bare.is_empty() {
            words.push(Word {
                at: start..start + bare.len(),
                folded: fold(bare),
            });
        }
    }
    words
}

/// Whether any of these words is in one of the places.
fn is_kept(words: &[Word], kept: &[Range<usize>]) -> bool {
    let mut places = kept.iter();
    places.any(|at| {
        let mut words = words.iter();
        words.any(|word| word.at.start < at.end && at.start < word.at.end)
    })
}

fn joined(words: &[Word]) -> String {
    words.iter().map(|word| word.folded.as_str()).collect()
}

/// A way to say one person's name that nobody else shares.
struct Form<'a> {
    /// The place of the person in the roster.
    person: usize,
    text: &'a str,
    /// Its folded words.
    parts: Vec<String>,
    sound: String,
}

/// The names of a roster, prepared for comparing.
pub struct Names<'a> {
    forms: Vec<Form<'a>>,
    /// Every way to say a name, folded without spaces, and its person if there is only one.
    known: Vec<(String, Option<usize>)>,
    /// Folded words of every name.
    parts: Vec<String>,
    protected: Vec<String>,
}

impl<'a> Names<'a> {
    pub fn new(roster: &'a MatchRoster) -> Self {
        let folded = |text: &str| text.split_whitespace().map(fold).collect::<Vec<_>>();
        let (mut forms, mut known) = (Vec::new(), Vec::new());
        for form in roster.forms() {
            let person = match form.people[..] {
                [only] => roster
                    .people()
                    .position(|person| std::ptr::eq(person, only)),
                _ => None,
            };
            let parts = folded(form.text);
            known.push((parts.concat(), person));
            forms.extend(person.map(|person| Form {
                person,
                text: form.text,
                sound: sound(&parts.concat()),
                parts,
            }));
        }
        let clubs = roster.clubs.iter();
        let clubs = clubs.flat_map(|club| club.spoken.iter().chain([&club.club]));
        let protected = PROTECTED.iter().map(ToString::to_string);
        Self {
            forms,
            known,
            parts: roster.people().flat_map(|p| folded(&p.name)).collect(),
            protected: protected.chain(clubs.flat_map(|c| folded(c))).collect(),
        }
    }

    /// Whether a caption holds words that a fix could be accepted for. If not, asking the model
    /// is pointless. The places in `kept` stay as they are.
    pub fn may_need_a_fix(&self, caption: &str, kept: &[Range<usize>]) -> bool {
        let words = words(caption);
        (1..=MOST_WORDS).any(|length| {
            let mut places = words.windows(length);
            places.any(|heard| !is_kept(heard, kept) && self.heard_as(caption, heard).is_some())
        })
    }

    /// Applies the fixes that can be trusted. `None` if there are none. The places in `kept` were
    /// changed before. They stay, and count as changed.
    pub fn correct(
        &self,
        caption: &str,
        kept: &[Range<usize>],
        fixes: &[Fix],
    ) -> Option<Corrected> {
        let spoken = words(caption);
        let mut accepted: Vec<(Range<usize>, &str)> = Vec::new();
        for fix in fixes {
            let heard = words(&fix.heard);
            if heard.is_empty() || heard.len() > MOST_WORDS {
                continue;
            }
            let mut places = spoken.windows(heard.len()).filter(|place| {
                let pairs = place.iter().zip(&heard);
                pairs
                    .into_iter()
                    .all(|(one, other)| one.folded == other.folded)
            });
            // Said twice, it is unclear which one the model means.
            let (Some(place), None) = (places.next(), places.next()) else {
                continue;
            };
            let proposed = fold(&fix.name);
            let known = self.known.iter().find(|(known, _)| *known == proposed);
            if is_kept(place, kept) {
                continue;
            }
            let Some(form) = self.heard_as(caption, place) else {
                continue;
            };
            let change = (place[0].at.start..place[place.len() - 1].at.end, form.text);
            // The model must mean the same person, and a shared name does not tell who it is.
            if known.is_some_and(|(_, person)| *person == Some(form.person))
                && !accepted.contains(&change)
            {
                accepted.push(change);
            }
        }
        let all = accepted.clone();
        // Of two fixes that share words, neither can be trusted.
        accepted.retain(|(at, _)| {
            let shared = all
                .iter()
                .filter(|(o, _)| o.start < at.end && at.start < o.end);
            shared.count() == 1
        });
        if accepted.is_empty() {
            return None;
        }
        accepted.extend(kept.iter().map(|at| (at.clone(), &caption[at.clone()])));
        accepted.sort_by_key(|(at, _)| at.start);
        let (mut text, mut names, mut from) = (String::new(), Vec::new(), 0);
        for (at, name) in accepted {
            text.push_str(&caption[from..at.start]);
            names.push(text.len()..text.len() + name.len());
            text.push_str(name);
            from = at.end;
        }
        text.push_str(&caption[from..]);
        Some(Corrected {
            text: text.into(),
            names: names.into(),
        })
    }

    /// The name that these words were misheard from, if there is no doubt about it.
    fn heard_as(&self, caption: &str, heard: &[Word]) -> Option<&Form<'a>> {
        let (first, last) = (heard.first()?, heard.last()?);
        let text = &caption[first.at.start..last.at.end];
        let joined = joined(heard);
        let is_known = |word: &str| self.parts.iter().any(|part| part == word);
        // The recognizer writes names with a capital, so “burn” and “rise” are ordinary words.
        if !text.starts_with(char::is_uppercase)
            || text.contains(char::is_numeric)
            // A name does not run past a comma or the end of a sentence.
            || text.contains([',', '.', '?', '!', ':', ';'])
            || heard.iter().any(|word| self.protected.contains(&word.folded))
            // It was heard right.
            || is_known(&joined)
            || self.known.iter().any(|(known, _)| *known == joined)
        {
            return None;
        }
        let sounds = sound(&joined);
        let similar = |form: &Form| similarity(&sounds, &form.sound);
        let best = self
            .forms
            .iter()
            .max_by(|a, b| similar(a).total_cmp(&similar(b)))?;
        let most = similar(best);
        let others = self.forms.iter().filter(|form| form.person != best.person);
        let least = if heard.len() == 1 {
            LEAST_SIMILAR_WORD
        } else {
            LEAST_SIMILAR
        };
        if most < least || others.into_iter().any(|form| similar(form) >= most) {
            return None;
        }
        // One of the words is the name of someone else, so it was heard right.
        let is_other = |word: &Word| is_known(&word.folded) && !best.parts.contains(&word.folded);
        // Every word of the name is there, so the change would only take words away.
        let holds_all = best
            .parts
            .iter()
            .all(|part| heard.iter().any(|w| w.folded == *part));
        // The name sounds as much like fewer of the words, so another one does not belong to it.
        let is_extra = |rest: &[Word]| {
            !rest.is_empty() && similarity(&sound(&self::joined(rest)), &best.sound) >= most
        };
        // Nobody hears the difference between Fernandez and Fernandes, so it was not misheard.
        let is_other_spelling = heard.len() == 1 && sounds == best.sound;
        let is_doubtful = is_other_spelling
            || heard.iter().any(is_other)
            || holds_all
            || is_extra(&heard[1..])
            || is_extra(&heard[..heard.len() - 1]);
        (!is_doubtful).then_some(best)
    }
}

/// For setting the limit.
pub fn resemblance(heard: &str, name: &str) -> f32 {
    similarity(&sound(&fold(heard)), &sound(&fold(name)))
}

/// Compares two texts from [`sound`]. Consonants count twice.
fn similarity(a: &str, b: &str) -> f32 {
    let consonants = |text: &str| text.replace(['a', 'e', 'i', 'o', 'u', 'y'], "");
    (closeness(a, b) + closeness(&consonants(a), &consonants(b))) / 2.0
}

/// Spells letters that sound the same in one way, so that “Cirksi” resembles “Zirkzee”.
fn sound(folded: &str) -> String {
    let letters = folded.replace("ph", "f").replace('z', "s");
    let mut next = letters.chars().skip(1);
    letters
        .chars()
        .map(|letter| match (letter, next.next()) {
            ('c', Some('e' | 'i' | 'y')) => 's',
            ('c', _) => 'k',
            _ => letter,
        })
        .collect()
}

/// One minus the edit distance divided by the longer length.
fn closeness(a: &str, b: &str) -> f32 {
    let b: Vec<char> = b.chars().collect();
    let mut row: Vec<usize> = (0..=b.len()).collect();
    let mut length = 0;
    for x in a.chars() {
        length += 1;
        let mut diagonal = row[0];
        row[0] = length;
        for (j, y) in b.iter().enumerate() {
            let substitute = diagonal + usize::from(x != *y);
            diagonal = row[j + 1];
            row[j + 1] = substitute.min(diagonal + 1).min(row[j] + 1);
        }
    }
    match length.max(b.len()) {
        0 => 0.0,
        longest => 1.0 - row[b.len()] as f32 / longest as f32,
    }
}

/// Lowercase letters and digits only, without the accents found in players' names.
pub fn fold(text: &str) -> String {
    text.chars()
        .flat_map(char::to_lowercase)
        .filter(|letter| letter.is_alphanumeric())
        .map(|letter| match letter {
            'á' | 'à' | 'â' | 'ä' | 'ã' | 'å' | 'ą' | 'ă' => 'a',
            'ç' | 'ć' | 'č' => 'c',
            'đ' => 'd',
            'é' | 'è' | 'ê' | 'ë' | 'ę' | 'ě' => 'e',
            'ğ' => 'g',
            'í' | 'ì' | 'î' | 'ï' | 'ı' => 'i',
            'ł' => 'l',
            'ñ' | 'ń' | 'ň' => 'n',
            'ó' | 'ò' | 'ô' | 'ö' | 'õ' | 'ø' | 'ő' => 'o',
            'ř' => 'r',
            'š' | 'ś' | 'ş' | 'ș' => 's',
            'ț' | 'ţ' => 't',
            'ú' | 'ù' | 'û' | 'ü' | 'ů' | 'ű' => 'u',
            'ý' | 'ÿ' => 'y',
            'ž' | 'ź' | 'ż' => 'z',
            other => other,
        })
        .collect()
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use crate::domain::roster::tests::{person, roster};

    pub fn squads() -> MatchRoster {
        let people = |names: &[&str]| names.iter().map(|name| person(name, "", "")).collect();
        let home = [
            "Tyrone Mings",
            "Jayden Bogle",
            "Erling Haaland",
            "Dan Burn",
            "Matty Cash",
            "Ben White",
            "Declan Rice",
        ];
        let away = [
            "Joshua Zirkzee",
            "Benjamin Šeško",
            "Joe White",
            "Savinho",
            "Lamare Bogarde",
        ];
        let mut home = roster("Leeds United", people(&home));
        home.spoken = vec!["Leeds".into()];
        MatchRoster::new(home, roster("Everton", people(&away))).unwrap()
    }

    fn correct(caption: &str, fixes: &[(&str, &str)]) -> Option<Corrected> {
        let fix = |(heard, name): &(&str, &str)| Fix {
            heard: heard.to_string(),
            name: name.to_string(),
        };
        let fixes: Vec<_> = fixes.iter().map(fix).collect();
        let squads = squads();
        let names = Names::new(&squads);
        let corrected = names.correct(caption, &[], &fixes);
        assert!(corrected.is_none() || names.may_need_a_fix(caption, &[]));
        corrected
    }

    #[test]
    fn words_that_sound_like_a_name_are_replaced() {
        for (caption, heard, name, expected) in [
            (
                "Over Tyro things, and out.",
                "Tyro things",
                "Tyrone Mings",
                "Over Tyrone Mings, and out.",
            ),
            // The model gives the full name, but only the surname was said.
            (
                "Harland's shot",
                "Harland's",
                "Erling Haaland",
                "Haaland's shot",
            ),
            ("On to Cirksi.", "Cirksi", "Zirkzee", "On to Zirkzee."),
            (
                "Jaden Vogel runs",
                "Jaden Vogel",
                "Bogle",
                "Jayden Bogle runs",
            ),
            ("Shesko’s free kick", "Shesko", "Sesko", "Šeško’s free kick"),
        ] {
            let corrected = correct(caption, &[(heard, name)]).expect(caption);
            assert_eq!(&*corrected.text, expected);
        }
    }

    #[test]
    fn a_fix_with_any_doubt_is_rejected() {
        for (caption, heard, name) in [
            // Not in the caption, or there twice.
            ("Harland shoots", "Holland", "Haaland"),
            ("Harland to Harland", "Harland", "Haaland"),
            ("Harland shoots", "", "Haaland"),
            // Not in the roster, or shared by two people.
            ("Priestley's ball", "Priestley", "Prestianni"),
            ("Harland's ball", "Harland", "Harland"),
            ("Whyte with it", "Whyte", "White"),
            // Does not sound alike.
            ("Somebody shoots", "Somebody", "Savinho"),
            ("Menou with it", "Menou", "Tyrone Mings"),
            ("Barnett shoots", "Barnett", "Dan Burn"),
            // Sounds more like someone else.
            ("Bogard with it", "Bogard", "Jayden Bogle"),
            // Ordinary words that are also names, or sound like them.
            ("He can burn past him", "burn", "Dan Burn"),
            ("They like the rise of it", "rise", "Declan Rice"),
            // Heard right.
            ("Rice with it", "Rice", "Declan Rice"),
            ("Sesko with it", "Sesko", "Benjamin Šeško"),
            ("Big Haaland with it", "Big Haaland", "Haaland"),
            ("Ben White with it", "Ben White", "Joe White"),
            // Another name that sounds the same.
            ("Zirksee with it", "Zirksee", "Zirkzee"),
            // Words around the name, or a comma inside it.
            ("Harland with it", "Harland with", "Haaland"),
            ("Tyro, things go on", "Tyro, things", "Tyrone Mings"),
            // Scores, negation, actions and clubs.
            ("It is 2 1 now", "2 1", "Savinho"),
            ("Not Harland", "Not Harland", "Haaland"),
            ("Saves it", "Saves", "Savinho"),
            ("Leeds win it", "Leeds", "Mings"),
        ] {
            assert_eq!(correct(caption, &[(heard, name)]), None, "{caption}");
        }
    }

    #[test]
    fn each_fix_is_judged_alone_and_overlapping_ones_are_dropped() {
        let fixes = [
            ("Cirksi", "Zirkzee"),
            ("Harland", "Haaland"),
            ("Harland", "Haaland"),
            ("Menou", "Mings"),
        ];
        let corrected = correct("Harland to Menou, on to Cirksi", &fixes).unwrap();
        assert_eq!(&*corrected.text, "Haaland to Menou, on to Zirkzee");
        let marked = corrected.names.iter().map(|at| &corrected.text[at.clone()]);
        assert_eq!(marked.collect::<Vec<_>>(), ["Haaland", "Zirkzee"]);
        // Two fixes that share a word.
        let (both, one) = (("Erlin Harland", "Haaland"), ("Harland", "Haaland"));
        assert!(correct("Erlin Harland runs", &[both]).is_some());
        assert!(correct("Erlin Harland runs", &[one]).is_some());
        assert_eq!(correct("Erlin Harland runs", &[both, one]), None);
    }

    #[test]
    fn captions_without_a_doubtful_name_need_no_fix() {
        let squads = squads();
        let names = Names::new(&squads);
        for caption in ["Rice finds Haaland.", "What a save!", "", "It is 2 1 now"] {
            assert!(!names.may_need_a_fix(caption, &[]), "{caption}");
        }
    }
}
