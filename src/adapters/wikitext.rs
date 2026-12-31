//! Reads the squad and the manager from the wikitext of a club's page, and nothing else on it.
//! The text is untrusted.

use super::web::plain;
use crate::domain::roster::{MOST_PEOPLE, Person, Role};

/// The two known squad templates.
const PLAYER: [&str; 2] = ["fs player", "football squad player"];
const FEWEST_PLAYERS: usize = 11;
/// Words in the headings of lists that are not the first team.
const OTHER_TEAMS: [&str; 9] = [
    "loan", "reserve", "academy", "under", "women", "retired", "former", "youth", "other",
];

/// The first team and its manager, or `None` if either cannot be read.
pub fn people(page: &str) -> Option<Vec<Person>> {
    let page = without_comments(page);
    let mut people = first_team(&page);
    if people.len() < FEWEST_PLAYERS {
        return None;
    }
    people.push(manager(&page)?);
    Some(people)
}

fn first_team(page: &str) -> Vec<Person> {
    let mut players = Vec::new();
    let mut is_first_team = true;
    let mut rest = page;
    while let Some(start) = rest.find("{{") {
        if let Some(heading) = last_heading(&rest[..start]) {
            let heading = heading.to_lowercase();
            // The first list on the page is the first team. Later sections hold other people.
            if players.len() >= FEWEST_PLAYERS {
                break;
            }
            players.clear();
            is_first_team = !OTHER_TEAMS.iter().any(|word| heading.contains(word));
        }
        rest = &rest[start + 2..];
        let name = rest.split(['|', '}', '\n']).next().unwrap_or_default();
        let name = name.trim().replace('_', " ").to_lowercase();
        if !is_first_team || !PLAYER.contains(&name.as_str()) {
            continue;
        }
        let Some(inner) = template(rest) else {
            break;
        };
        let values = parameters(inner);
        let value = |key| values.iter().find(|(name, _)| name == key).map(|(_, v)| *v);
        let nation = value("nat").map(plain).filter(|nation| !nation.is_empty());
        if let Some((name, page)) = value("name").and_then(name_and_page)
            && players.len() < MOST_PEOPLE
        {
            players.push(Person::new(name, Role::Player, nation, page));
        }
        rest = &rest[inner.len()..];
    }
    if players.len() < FEWEST_PLAYERS {
        players.clear();
    }
    players
}

fn manager(page: &str) -> Option<Person> {
    // The infobox comes first on the page, and its name is ASCII.
    let start = page.to_ascii_lowercase().find("{{infobox football club")?;
    let infobox = template(&page[start + 2..])?;
    let values = parameters(infobox);
    let value = |key: &str| {
        let value = values.iter().find(|(name, _)| name == key);
        value.and_then(|(_, value)| name_and_page(value))
    };
    let (name, page) = value("manager").or_else(|| value("coach"))?;
    Some(Person::new(name, Role::Manager, None, page))
}

fn without_comments(page: &str) -> String {
    let mut clean = String::with_capacity(page.len());
    let mut rest = page;
    while let Some(start) = rest.find("<!--") {
        clean.push_str(&rest[..start]);
        rest = rest[start..].split_once("-->").map_or("", |(_, rest)| rest);
    }
    clean + rest
}

fn last_heading(text: &str) -> Option<&str> {
    let is_heading = |line: &&str| line.starts_with("==") && line.trim_end().ends_with("==");
    text.lines().rfind(is_heading)
}

/// The inside of a template whose opening braces were just passed.
fn template(text: &str) -> Option<&str> {
    let mut depth = 1;
    let bytes = text.as_bytes();
    let mut at = 0;
    while at + 1 < bytes.len() {
        match &bytes[at..at + 2] {
            b"{{" => depth += 1,
            b"}}" => {
                depth -= 1;
                if depth == 0 {
                    return Some(&text[..at]);
                }
            }
            _ => {
                at += 1;
                continue;
            }
        }
        at += 2;
    }
    None
}

/// The named values of a template. A bar inside a link or another template does not split them.
fn parameters(inner: &str) -> Vec<(String, &str)> {
    let mut parts = Vec::new();
    let (mut depth, mut from) = (0_i32, 0);
    for (at, letter) in inner.char_indices() {
        match letter {
            '{' | '[' => depth += 1,
            '}' | ']' => depth -= 1,
            '|' if depth == 0 => {
                parts.push(&inner[from..at]);
                from = at + 1;
            }
            _ => {}
        }
    }
    parts.push(&inner[from..]);
    let named = parts.into_iter().skip(1).filter_map(|part| {
        let (name, value) = part.split_once('=')?;
        Some((name.trim().to_lowercase(), value.trim()))
    });
    named.collect()
}

/// A person's name, and the page it links to.
fn name_and_page(value: &str) -> Option<(String, Option<String>)> {
    let link = value
        .split_once("[[")
        .and_then(|(_, rest)| rest.split_once("]]"));
    let (shown, page) = match link {
        Some((link, _)) => {
            let (page, shown) = link.split_once('|').unwrap_or((link, link));
            let page = page.split('#').next().unwrap_or_default();
            (shown, Some(plain(page)))
        }
        None => (value, None),
    };
    let name = plain(&shown.replace("''", "").replace("&nbsp;", " "));
    // Anything else is markup this reader does not know.
    let is_name = |letter: char| letter.is_alphabetic() || " -'’.‘ʻ".contains(letter);
    let page = page.filter(|page| !page.is_empty() && !page.contains([':', '<', '{', '[', '|']));
    (name.chars().any(char::is_alphabetic) && name.chars().all(is_name)).then_some((name, page))
}

#[cfg(test)]
pub mod tests {
    use super::*;

    /// A made-up page in the shape of a real one.
    pub fn page(template: &str, manager: &str) -> String {
        let player = |name: &str| format!("{{{{{template}|no=1|nat=JPN|pos=GK|name={name}}}}}\n");
        let team = |of: &str| -> String {
            let players = (b'A'..=b'L').map(|x| player(&format!("[[{of} {}]]", char::from(x))));
            players.collect()
        };
        format!(
            "{{{{Infobox football club\n| clubname = X\n| ground = {{{{nowrap|A|b=c}}}}\n| manager = \
             {manager}\n| league = Y}}}}\n==History==\nText {{{{fs player broken\n==Players==\n\
             ===First-team squad===\n{{{{Fs start}}}}\n{}<!-- {} -->{}{}{{{{Fs end}}}}\n\
             ===Out on loan===\n{}===Academy===\n{}",
            team("First"),
            player("[[Hidden One]]"),
            player("[[Murillo (footballer)|Murillo]]|other=[[Captain (football)|captain]]"),
            player("Plain Name"),
            team("Loaned"),
            team("Young"),
        )
    }

    #[test]
    fn both_templates_give_only_the_first_team() {
        for template in ["Fs player", "football squad player"] {
            let people = people(&page(
                template,
                "[[Ann Boss (manager)|Ann Boss]] (caretaker)",
            ));
            let people = people.unwrap();
            assert_eq!(people.len(), 15);
            assert!(people[..12].iter().all(|p| p.name.starts_with("First ")));
            assert_eq!(people[0].nation.as_deref(), Some("JPN"));
            assert_eq!(people[12].name, "Murillo");
            assert_eq!(people[12].page.as_deref(), Some("Murillo (footballer)"));
            assert_eq!(
                (people[13].name.as_str(), &people[13].page),
                ("Plain Name", &None)
            );
            assert_eq!(people[14].role, Role::Manager);
            assert_eq!(people[14].name, "Ann Boss");
            assert_eq!(people[14].page.as_deref(), Some("Ann Boss (manager)"));
        }
    }

    #[test]
    fn a_page_without_a_squad_or_manager_is_unreadable() {
        assert_eq!(people(&page("fs player", "")), None);
        assert_eq!(people(&page("fs player", "{{vacant}}")), None);
        assert_eq!(people(&page("another template", "[[Ann Boss]]")), None);
        for text in [
            "",
            "{{",
            "{{Infobox football club",
            "[[|",
            "==",
            "{{fs player|name=[[é",
        ] {
            assert_eq!(people(text), None);
        }
    }

    #[test]
    fn only_plain_names_of_a_sensible_length_are_kept() {
        let name = |value: &str| name_and_page(value).map(|(name, _)| name);
        assert_eq!(
            name("[[X|Kylian ''Mbappé'']]<ref>1</ref>").as_deref(),
            Some("Kylian Mbappé")
        );
        assert_eq!(name("Said &amp; <b>Done</b>"), None);
        assert_eq!(name("{{sort|a|b}}"), None);
        assert_eq!(name(&"é".repeat(5000)).unwrap().chars().count(), 80);
        assert_eq!(name_and_page("[[:File:x.png|Name]]").unwrap().1, None);
        let crowd = "{{fs player|name=[[A B]]}}".repeat(500);
        assert_eq!(first_team(&crowd).len(), MOST_PEOPLE);
    }
}
