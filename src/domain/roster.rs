//! The people of a match and the names they go by.

use serde::{Deserialize, Serialize};

use super::clubs::{CLUBS, Club};
use super::match_info::Lineup;
use super::names::fold;

/// No squad page lists more people than this.
pub const MOST_PEOPLE: usize = 100;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ClubRoster {
    pub club: String,
    /// Other names of the club.
    #[serde(default)]
    pub spoken: Vec<String>,
    pub people: Vec<Person>,
    /// `None` if it came from a match sheet.
    pub source: Option<Page>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Person {
    pub name: String,
    pub role: Role,
    /// What commentators call this person when not using the full name.
    pub surname: String,
    /// The country code the source gives, such as “JPN”.
    pub nation: Option<String>,
    /// The title of the person's own page.
    pub page: Option<String>,
    pub korean: Option<KoreanName>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Role {
    Player,
    Manager,
}

/// Where a roster came from, for its credit.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Page {
    pub title: String,
    pub link: String,
    pub revision: u64,
    /// Seconds since 1970.
    pub fetched: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct KoreanName {
    /// The title of the Korean page, for its credit.
    pub title: String,
    pub link: String,
    pub full: String,
    /// `None` if the title does not show which part it is.
    pub surname: Option<String>,
}

impl ClubRoster {
    /// The Premier League club this is. A match sheet can write its name in another way.
    pub fn known_club(&self) -> Option<&'static Club> {
        CLUBS
            .iter()
            .find(|club| self.club == club.name || self.spoken.iter().any(|s| s == club.name))
    }
}

impl Person {
    pub fn new(name: String, role: Role, nation: Option<String>, page: Option<String>) -> Self {
        // Sources differ in how they write “O'Reilly”.
        let name = name.replace(['’', '‘'], "'");
        Self {
            surname: surname(&name, nation.as_deref()),
            name,
            role,
            nation,
            page,
            korean: None,
        }
    }

    /// Takes the name from the title of the person's Korean page.
    pub fn set_korean(&mut self, title: String, link: String) {
        // The rest is a note, as in “무릴루 (2002년)”.
        let full = title
            .split('(')
            .next()
            .unwrap_or_default()
            .trim()
            .to_owned();
        let words: Vec<_> = full.split_whitespace().collect();
        let fits = words.len() == self.name.split_whitespace().count();
        // A title with more words than a one-word name is a full legal name.
        if words.is_empty() || (!fits && !self.name.contains(' ')) {
            return;
        }
        // “van Dijk” takes two words in Korean as well.
        let length = self.surname.split_whitespace().count();
        let family_first = matches!(self.nation.as_deref(), Some("JPN" | "CHN" | "HUN"));
        let surname = fits.then(|| {
            let start = if family_first {
                0
            } else {
                words.len() - length
            };
            words[start..start + length].join(" ")
        });
        self.korean = Some(KoreanName {
            title,
            link,
            full,
            surname,
        });
    }
}

/// Words that start a longer surname, as in “De Zerbi”.
const PARTICLES: [&str; 14] = [
    "al", "da", "de", "del", "der", "di", "dos", "el", "la", "le", "mac", "ten", "van", "von",
];

fn surname(name: &str, nation: Option<&str>) -> String {
    let words: Vec<_> = name.split_whitespace().collect();
    // Their names keep the family name first in English.
    if matches!(nation, Some("KOR" | "PRK" | "CHN")) {
        return words.first().map_or("", |word| word).to_owned();
    }
    let last = words.len().saturating_sub(1);
    let is_particle = |word: &&str| PARTICLES.contains(&word.to_lowercase().as_str());
    let first = words[..last].iter().skip(1).position(is_particle);
    words[first.map_or(last, |at| at + 1)..].join(" ")
}

/// The initial and the rest of a name such as “A. Isak”.
fn shortened(name: &str) -> Option<(&str, &str)> {
    let (initial, rest) = name.trim().split_once('.')?;
    (initial.chars().count() == 1).then_some((initial, rest.trim()))
}

/// Finds each named player in the squad: by the full name, or else by the first initial and the
/// surname. A match counts only if nobody else fits.
fn in_squad(named: &[&str], squad: &[Person]) -> Vec<Option<usize>> {
    let has_name = |name: &str, person: &Person| fold(name) == fold(&person.name);
    let is_short_for = |name: &str, person: &Person| {
        shortened(name).is_some_and(|(initial, rest)| {
            let after_first = person.name.split_once(' ').map_or("", |(_, rest)| rest);
            fold(&person.name).starts_with(&fold(initial))
                && [&person.surname, after_first]
                    .iter()
                    .any(|n| fold(n) == fold(rest))
        })
    };
    let mut found = vec![None; named.len()];
    for fits in [&has_name as &dyn Fn(&str, &Person) -> bool, &is_short_for] {
        let taken = found.clone();
        let free = |index: &usize| !taken.contains(&Some(*index));
        let fitting: Vec<Vec<usize>> = named
            .iter()
            .map(|name| {
                let all = (0..squad.len()).filter(free);
                all.filter(|index| fits(name, &squad[*index])).collect()
            })
            .collect();
        for (at, own) in fitting.iter().enumerate() {
            if let [index] = own[..]
                && found[at].is_none()
                && fitting
                    .iter()
                    .filter(|other| other.contains(&index))
                    .count()
                    == 1
            {
                found[at] = Some(index);
            }
        }
    }
    found
}

/// Both clubs of a match.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MatchRoster {
    pub clubs: [ClubRoster; 2],
    /// A higher one is newer.
    pub revision: u32,
}

/// One way to say a name.
#[derive(Debug, PartialEq, Eq)]
pub struct Form<'a> {
    pub text: &'a str,
    /// More than one person means that the form alone does not tell who it is.
    pub people: Vec<&'a Person>,
}

impl MatchRoster {
    /// `None` if both are the same club.
    pub fn new(home: ClubRoster, away: ClubRoster) -> Option<Self> {
        (home.club != away.club).then_some(Self {
            clubs: [home, away],
            revision: 0,
        })
    }

    /// Keeps only the managers and the players of these lineups, which are in the order of the
    /// clubs. Also returns how many of the players were in the squads.
    pub fn with_lineups(mut self, lineups: &[Lineup; 2]) -> (Self, usize) {
        let mut matched = 0;
        for (club, lineup) in self.clubs.iter_mut().zip(lineups) {
            let people = std::mem::take(&mut club.people).into_iter();
            let (managers, squad): (Vec<_>, Vec<_>) =
                people.partition(|person| person.role == Role::Manager);
            let named = lineup.rows.iter().flatten().chain(&lineup.substitutes);
            let named: Vec<&str> = named.map(String::as_str).collect();
            let found = in_squad(&named, &squad);
            matched += found.iter().flatten().count();
            let players = named
                .into_iter()
                .zip(found)
                .map(|(name, found)| match found {
                    Some(index) => squad[index].clone(),
                    None => {
                        let name = shortened(name).map_or(name, |(_, rest)| rest);
                        Person::new(name.to_owned(), Role::Player, None, None)
                    }
                });
            club.people = players.chain(managers).collect();
        }
        (self, matched)
    }

    pub fn people(&self) -> impl Iterator<Item = &Person> {
        self.clubs.iter().flat_map(|club| &club.people)
    }

    /// Every full name and surname.
    pub fn forms(&self) -> Vec<Form<'_>> {
        let mut forms: Vec<Form> = Vec::new();
        for person in self.people() {
            let mut texts = vec![person.name.as_str(), person.surname.as_str()];
            texts.dedup();
            for text in texts {
                let same = |form: &&mut Form| form.text.to_lowercase() == text.to_lowercase();
                match forms.iter_mut().find(same) {
                    Some(form) => form.people.push(person),
                    None => forms.push(Form {
                        text,
                        people: vec![person],
                    }),
                }
            }
        }
        forms
    }

    /// English names with their Korean spelling. A shared surname has none.
    pub fn korean_names(&self) -> Vec<(&str, &str)> {
        let mut names = Vec::new();
        for form in self.forms() {
            if let [person] = form.people[..]
                && let Some(korean) = &person.korean
            {
                let is_full = form.text == person.name;
                let spelled = is_full.then_some(&korean.full);
                if let Some(spelled) = spelled.or(korean.surname.as_ref()) {
                    names.push((form.text, spelled.as_str()));
                }
            }
        }
        names
    }
}

#[cfg(test)]
pub mod tests {
    use super::*;

    pub fn person(name: &str, nation: &str, korean: &str) -> Person {
        let nation = (!nation.is_empty()).then(|| nation.to_owned());
        let mut person = Person::new(name.into(), Role::Player, nation, None);
        person.set_korean(korean.into(), String::new());
        person
    }

    pub fn roster(club: &str, people: Vec<Person>) -> ClubRoster {
        ClubRoster {
            club: club.into(),
            spoken: Vec::new(),
            people,
            source: None,
        }
    }

    #[test]
    fn surnames_are_what_commentators_say() {
        let said = |name, nation| person(name, nation, "").surname;
        assert_eq!(said("Bukayo Saka", "ENG"), "Saka");
        assert_eq!(said("Virgil van Dijk", "NED"), "van Dijk");
        assert_eq!(said("Micky van de Ven", "NED"), "van de Ven");
        assert_eq!(said("Alexis Mac Allister", "ARG"), "Mac Allister");
        assert_eq!(said("Roberto De Zerbi", ""), "De Zerbi");
        assert_eq!(said("Hwang Hee-chan", "KOR"), "Hwang");
        assert_eq!(said("Ao Tanaka", "JPN"), "Tanaka");
        assert_eq!(said("Murillo", "BRA"), "Murillo");
        assert_eq!(said("Nico O’Reilly", "ENG"), "O'Reilly");
        assert_eq!(said("", ""), "");
    }

    #[test]
    fn korean_names_follow_the_order_of_each_country() {
        let korean = |name, nation, title| {
            let korean = person(name, nation, title).korean;
            korean.map(|korean| (korean.full, korean.surname.unwrap_or_default()))
        };
        let names = |full: &str, surname: &str| Some((full.to_owned(), surname.to_owned()));
        let saka = korean("Bukayo Saka", "ENG", "부카요 사카");
        assert_eq!(saka, names("부카요 사카", "사카"));
        let suzuki = korean("Zion Suzuki", "JPN", "스즈키 자이온");
        assert_eq!(suzuki, names("스즈키 자이온", "스즈키"));
        let szoboszlai = korean("Dominik Szoboszlai", "HUN", "소보슬러이 도미니크");
        assert_eq!(szoboszlai, names("소보슬러이 도미니크", "소보슬러이"));
        let van_dijk = korean("Virgil van Dijk", "NED", "버질 판 데이크");
        assert_eq!(van_dijk, names("버질 판 데이크", "판 데이크"));
        let wu = korean("Wu Lei", "CHN", "우 레이 (축구 선수)");
        assert_eq!(wu, names("우 레이", "우"));
        let murillo = korean("Murillo", "BRA", "무릴루 (2002년)");
        assert_eq!(murillo, names("무릴루", "무릴루"));
        // The number of words differs, so the surname is unknown.
        let hwang = korean("Hwang Hee-chan", "KOR", "황희찬");
        assert_eq!(hwang, names("황희찬", ""));
        // A full legal name must not replace a short one.
        assert_eq!(korean("Morato", "BRA", "펠리피 호드리게스 다 시우바"), None);
        assert_eq!(korean("Someone", "", "(1990년)"), None);
    }

    #[test]
    fn a_match_sheet_can_write_a_club_in_another_way() {
        let mut club = roster("Brighton & Hove Albion", Vec::new());
        assert!(club.known_club().is_none());
        club.spoken = vec!["Brighton".into()];
        assert_eq!(club.known_club().unwrap().id, "brighton");
    }

    #[test]
    fn a_shared_surname_is_ambiguous_and_has_no_korean_name() {
        let home = roster(
            "A",
            vec![
                person("Ben White", "", "벤 화이트"),
                person("Rodri", "", "로드리"),
            ],
        );
        let away = roster("B", vec![person("Joe White", "", "조 화이트")]);
        assert_eq!(MatchRoster::new(home.clone(), home.clone()), None);
        let both = MatchRoster::new(home, away).unwrap();
        let forms = both.forms();
        let count = |text| {
            let form = forms.iter().find(|form| form.text == text);
            form.map(|form| form.people.len())
        };
        assert_eq!(count("White"), Some(2));
        assert_eq!(count("Ben White"), Some(1));
        assert_eq!(count("Rodri"), Some(1));
        let korean = [
            ("Ben White", "벤 화이트"),
            ("Rodri", "로드리"),
            ("Joe White", "조 화이트"),
        ];
        assert_eq!(both.korean_names(), korean);
    }

    #[test]
    fn a_lineup_keeps_the_squad_entries_it_can_tell_apart() {
        let mut manager = person("Andoni Iraola", "", "");
        manager.role = Role::Manager;
        let home = vec![
            person("Alexander Isak", "", "알렉산데르 이사크"),
            person("Víctor Muñoz", "", ""),
            person("Virgil van Dijk", "", ""),
            person("Joe White", "", ""),
            person("Jack White", "", ""),
            person("Not Playing", "", ""),
            manager,
        ];
        let away = vec![person("Same Name", "", ""), person("Matt O’Reilly", "", "")];
        let full = MatchRoster::new(roster("A", home), roster("B", away)).unwrap();
        let lineup = |starters: &[&str], substitute: &str| Lineup {
            formation: None,
            rows: vec![starters.iter().map(ToString::to_string).collect()],
            substitutes: vec![substitute.into()],
        };
        let starters = ["A. Isak", "victor munoz", "V. Van Dijk", "J. White"];
        let lineups = [
            lineup(&starters, "N. Newcomer"),
            // Two lineup players fit one squad player, so neither is matched.
            lineup(&["S. Name", "S. Name"], "M. O'Reilly"),
        ];
        let (matchday, matched) = full.with_lineups(&lineups);
        let names = |club: usize| -> Vec<&str> {
            let people = matchday.clubs[club].people.iter();
            people.map(|person| person.name.as_str()).collect()
        };
        let expected = [
            "Alexander Isak",
            "Víctor Muñoz",
            "Virgil van Dijk",
            "White",
            "Newcomer",
            "Andoni Iraola",
        ];
        assert_eq!(names(0), expected);
        assert_eq!(names(1), ["Name", "Name", "Matt O'Reilly"]);
        assert_eq!(matched, 4);
        let has_korean = |index: usize| matchday.clubs[0].people[index].korean.is_some();
        assert!(has_korean(0) && !has_korean(4));
        // With one White left, the surname tells who it is.
        let forms = matchday.forms();
        let white = forms.iter().find(|form| form.text == "White").unwrap();
        assert_eq!(white.people.len(), 1);
    }
}
