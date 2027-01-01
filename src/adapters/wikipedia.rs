//! Reads squads, managers and Korean names from Wikipedia. Only this file knows its page titles
//! and JSON.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use jiff::Timestamp;
use reqwest::header::{HeaderMap, HeaderValue, USER_AGENT};
use reqwest::{StatusCode, Url};
use serde::Deserialize;

use super::web::{Web, header_number, plain};
use super::wikitext;
use crate::app::rosters::RosterSource;
use crate::app::session::Pending;
use crate::app::status::Reporter;
use crate::domain::clubs::Club;
use crate::domain::roster::{ClubRoster, Page};
use crate::domain::status::Problem;
use crate::domain::web::{WebFailure, WebSource};

const ENDPOINT: &str = "https://en.wikipedia.org/w/api.php";
const ENGLISH: &str = "https://en.wikipedia.org/wiki/";
const KOREAN: &str = "https://ko.wikipedia.org/wiki/";
/// The most pages in one request.
const PAGES: usize = 50;
/// How long to wait after HTTP 429 that gives no time.
const WAIT: u32 = 60;

/// Our own club ID and the title of its page. Update it with the club list.
const CLUBS: [(&str, &str); 20] = [
    ("arsenal", "Arsenal F.C."),
    ("aston-villa", "Aston Villa F.C."),
    ("bournemouth", "AFC Bournemouth"),
    ("brentford", "Brentford F.C."),
    ("brighton", "Brighton & Hove Albion F.C."),
    ("chelsea", "Chelsea F.C."),
    ("coventry-city", "Coventry City F.C."),
    ("crystal-palace", "Crystal Palace F.C."),
    ("everton", "Everton F.C."),
    ("fulham", "Fulham F.C."),
    ("hull-city", "Hull City A.F.C."),
    ("ipswich-town", "Ipswich Town F.C."),
    ("leeds-united", "Leeds United F.C."),
    ("liverpool", "Liverpool F.C."),
    ("manchester-city", "Manchester City F.C."),
    ("manchester-united", "Manchester United F.C."),
    ("newcastle-united", "Newcastle United F.C."),
    ("nottingham-forest", "Nottingham Forest F.C."),
    ("sunderland", "Sunderland A.F.C."),
    ("tottenham-hotspur", "Tottenham Hotspur F.C."),
];

/// Parts of a title that is not a men's first team.
const OTHER_TEAMS: [&str; 11] = [
    "women", "kvinner", "féminin", "femenino", "frauen", "ladies", "w.f.c", "reserve", "academy",
    "youth", "under-",
];

#[derive(Deserialize)]
struct Envelope {
    /// Missing when a search finds nothing.
    #[serde(default)]
    query: Query,
}

#[derive(Default, Deserialize)]
#[serde(default)]
struct Query {
    normalized: Vec<Renamed>,
    redirects: Vec<Renamed>,
    pages: Vec<RawPage>,
}

#[derive(Deserialize)]
struct Renamed {
    from: String,
    to: String,
}

#[derive(Deserialize)]
struct RawPage {
    title: String,
    /// The place in a search result.
    #[serde(default)]
    index: u32,
    #[serde(default)]
    revisions: Vec<Revision>,
    #[serde(default)]
    langlinks: Vec<Titled>,
}

#[derive(Deserialize)]
struct Revision {
    revid: u64,
    slots: Slots,
}

#[derive(Deserialize)]
struct Slots {
    main: Slot,
}

#[derive(Deserialize)]
struct Slot {
    content: String,
}

#[derive(Deserialize)]
struct Titled {
    title: String,
}

impl Query {
    /// Follows a title to the page that answered for it.
    fn page(&self, title: &str) -> Option<&RawPage> {
        let follow = |title: &str, list: &[Renamed]| {
            let renamed = list.iter().find(|renamed| renamed.from == title);
            renamed.map_or(title.to_owned(), |renamed| renamed.to.clone())
        };
        let title = follow(&follow(title, &self.normalized), &self.redirects);
        self.pages.iter().find(|page| page.title == title)
    }
}

impl RawPage {
    fn roster(&self, club: Option<&Club>) -> Option<ClubRoster> {
        let revision = self.revisions.first()?;
        Some(ClubRoster {
            club: club.map_or_else(|| plain(&self.title), |club| club.name.to_owned()),
            spoken: Vec::new(),
            people: wikitext::people(&revision.slots.main.content)?,
            source: Some(Page {
                title: plain(&self.title),
                link: link(ENGLISH, &self.title)?,
                revision: revision.revid,
                fetched: Timestamp::now().as_second(),
            }),
        })
    }
}

fn link(wiki: &str, title: &str) -> Option<String> {
    let mut url = Url::parse(wiki).ok()?;
    let mut path = url.path_segments_mut().ok()?;
    path.pop_if_empty().push(&title.replace(' ', "_"));
    drop(path);
    Some(url.into())
}

#[derive(Clone)]
pub struct Wikipedia {
    web: Web,
    endpoint: String,
    /// `None` without usable contact details, which Wikipedia asks for.
    agent: Option<HeaderValue>,
    wait_until: Arc<Mutex<Option<Instant>>>,
    status: Reporter,
}

impl Wikipedia {
    pub fn new(web: Web, contact: Option<&str>, status: Reporter) -> Self {
        let contact = contact.map(str::trim).filter(|contact| !contact.is_empty());
        let agent = contact.and_then(|contact| {
            let version = env!("CARGO_PKG_VERSION");
            HeaderValue::from_str(&format!("CommentSmash/{version} ({contact})")).ok()
        });
        Self {
            web,
            endpoint: ENDPOINT.into(),
            agent,
            wait_until: Arc::default(),
            status,
        }
    }

    async fn club_pages(&self, clubs: &[&'static Club]) -> Vec<Result<ClubRoster, WebFailure>> {
        let title = |club: &Club| CLUBS.iter().find(|(id, _)| *id == club.id).map(|(_, t)| *t);
        let titles: Vec<_> = clubs.iter().filter_map(|club| title(club)).collect();
        let query = [
            ("titles", &*titles.join("|")),
            ("redirects", "1"),
            ("prop", "revisions"),
            ("rvprop", "ids|content"),
            ("rvslots", "main"),
        ];
        let reply = self.get("squads", &query).await;
        let read = |club: &&'static Club| {
            let query = reply.as_ref().map_err(|failure| *failure)?;
            let page = title(club).and_then(|title| query.page(title));
            page.and_then(|page| page.roster(Some(*club)))
                .ok_or_else(|| {
                    tracing::warn!(club = club.id, "page without a readable squad and manager");
                    WebFailure::Unusable
                })
        };
        clubs.iter().map(read).collect()
    }

    async fn find(&self, name: &str) -> Result<Vec<ClubRoster>, WebFailure> {
        // Letters only, so that the name cannot hold search commands.
        let name = name.replace(|letter: char| !letter.is_alphanumeric(), " ");
        let search = format!("{name} football club hastemplate:\"Infobox football club\"");
        let query = [
            ("generator", "search"),
            ("gsrsearch", &*search),
            ("gsrlimit", "5"),
            ("prop", "revisions"),
            ("rvprop", "ids|content"),
            ("rvslots", "main"),
        ];
        let mut pages = self.get("opponent", &query).await?.pages;
        pages.sort_by_key(|page| page.index);
        pages.retain(|page| {
            let title = page.title.to_lowercase();
            !OTHER_TEAMS.iter().any(|part| title.contains(part))
                && !title.ends_with(" b")
                && !title.ends_with(" ii")
        });
        Ok(pages.iter().filter_map(|page| page.roster(None)).collect())
    }

    async fn add_korean(&self, rosters: &mut [ClubRoster]) -> Result<(), WebFailure> {
        let people = || rosters.iter().flat_map(|roster| &roster.people);
        let mut titles: Vec<_> = people().filter_map(|person| person.page.clone()).collect();
        titles.sort_unstable();
        titles.dedup();
        let mut korean = HashMap::new();
        for some in titles.chunks(PAGES) {
            let query = [
                ("titles", &*some.join("|")),
                ("redirects", "1"),
                ("prop", "langlinks"),
                ("lllang", "ko"),
                ("lllimit", "max"),
            ];
            let reply = self.get("Korean names", &query).await?;
            for title in some {
                let page = reply.page(title);
                if let Some(found) = page.and_then(|page| page.langlinks.first()) {
                    korean.insert(title.clone(), plain(&found.title));
                }
            }
        }
        for person in rosters.iter_mut().flat_map(|roster| &mut roster.people) {
            let title = person.page.as_ref().and_then(|page| korean.get(page));
            if let Some(title) = title
                && let Some(link) = link(KOREAN, title)
            {
                person.set_korean(title.clone(), link);
            }
        }
        Ok(())
    }

    async fn get(&self, kind: &'static str, query: &[(&str, &str)]) -> Result<Query, WebFailure> {
        let agent = self.agent.clone().ok_or(WebFailure::NotConfigured);
        let sent = Instant::now();
        let result = match agent {
            Ok(agent) => self.send(agent, query).await,
            Err(failure) => Err(failure),
        };
        tracing::info!(
            source = "wikipedia",
            kind,
            duration_ms = sent.elapsed().as_millis() as u64,
            result = result
                .as_ref()
                .err()
                .map_or("Ok".into(), |e| format!("{e:?}")),
            "roster request"
        );
        if let Err(failure) = &result {
            let problem = Problem::WebFailed(WebSource::Wikipedia, *failure);
            self.status.problem(problem);
        }
        result
    }

    async fn send(&self, agent: HeaderValue, query: &[(&str, &str)]) -> Result<Query, WebFailure> {
        let wait_until = || {
            self.wait_until
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
        };
        if wait_until().is_some_and(|until| Instant::now() < until) {
            return Err(WebFailure::Busy);
        }
        let mut all = vec![
            ("action", "query"),
            ("format", "json"),
            ("formatversion", "2"),
        ];
        all.extend_from_slice(query);
        let headers = HeaderMap::from_iter([(USER_AGENT, agent)]);
        self.status.wikipedia_request();
        let reply = self.web.get(&self.endpoint, &all, headers).await?;
        match reply.status {
            StatusCode::OK => serde_json::from_slice::<Envelope>(&reply.body)
                .map(|envelope| envelope.query)
                .map_err(|_| WebFailure::Unusable),
            StatusCode::TOO_MANY_REQUESTS => {
                let seconds = header_number(&reply.headers, "retry-after").unwrap_or(WAIT);
                let wait = Duration::from_secs(seconds.min(3600).into());
                *wait_until() = Some(Instant::now() + wait);
                Err(WebFailure::Busy)
            }
            _ => Err(WebFailure::Unusable),
        }
    }
}

impl RosterSource for Wikipedia {
    fn clubs(&self, clubs: Vec<&'static Club>) -> Pending<Vec<Result<ClubRoster, WebFailure>>> {
        let wikipedia = self.clone();
        Box::pin(async move { wikipedia.club_pages(&clubs).await })
    }

    fn search(&self, name: &str) -> Pending<Result<Vec<ClubRoster>, WebFailure>> {
        let (wikipedia, name) = (self.clone(), name.to_owned());
        Box::pin(async move { wikipedia.find(&name).await })
    }

    fn with_korean(&self, mut rosters: Vec<ClubRoster>) -> Pending<Vec<ClubRoster>> {
        let wikipedia = self.clone();
        Box::pin(async move {
            // The reason is in the log and in Status. The squads work without these names.
            let _ = wikipedia.add_korean(&mut rosters).await;
            rosters
        })
    }
}

#[cfg(test)]
mod tests {
    use super::super::web::tests::Stub;
    use super::super::wikitext::tests::page;
    use super::*;
    use crate::app::status::{Status, tests::Silent};
    use crate::domain::clubs::by_id;
    use serde_json::{Value, json};

    fn source(stub: &Stub, contact: Option<&str>) -> Wikipedia {
        let (_, reporter) = Status::new(Arc::new(Silent));
        Wikipedia {
            endpoint: stub.address.clone(),
            ..Wikipedia::new(Web::without_encryption(), contact, reporter)
        }
    }

    fn found(title: &str, index: u32, text: &str) -> Value {
        json!({"title": title, "index": index,
            "revisions": [{"revid": 7, "slots": {"main": {"content": text}}}]})
    }

    fn reply(pages: &[Value]) -> String {
        json!({"query": {"pages": pages, "redirects": [{"from": "First A", "to": "Person A"}]}})
            .to_string()
    }

    fn clubs(ids: &[&str]) -> Vec<&'static Club> {
        ids.iter().map(|id| by_id(id).unwrap()).collect()
    }

    #[test]
    fn every_club_has_a_page() {
        for club in &crate::domain::clubs::CLUBS {
            assert_eq!(CLUBS.iter().filter(|(id, _)| *id == club.id).count(), 1);
        }
    }

    #[tokio::test]
    async fn both_clubs_share_one_request_and_fail_apart() {
        let stub = Stub::start(|request| {
            if request.contains("langlinks") {
                let page = json!({"title": "Person A", "langlinks": [{"title": "에이 퍼스트"}]});
                return (200, "", reply(&[page]));
            }
            let good = found(
                "Brighton & Hove Albion F.C.",
                0,
                &page("fs player", "[[Ann Boss]]"),
            );
            (200, "", reply(&[found("Everton F.C.", 0, "changed"), good]))
        });
        let source = source(&stub, Some("https://example.com"));
        let rosters = source.clubs(clubs(&["everton", "brighton"])).await;
        assert_eq!(rosters[0], Err(WebFailure::Unusable));
        let brighton = rosters[1].clone().unwrap();
        assert_eq!(brighton.club, "Brighton");
        let page = brighton.source.as_ref().unwrap();
        assert_eq!(page.revision, 7);
        let address = "https://en.wikipedia.org/wiki/Brighton_&_Hove_Albion_F.C.";
        assert_eq!(page.link, address);
        let brighton = source.with_korean(vec![brighton]).await.remove(0);
        // Its page has moved, and the template says Japan.
        let korean = brighton.people[0].korean.as_ref().unwrap();
        assert_eq!(korean.surname.as_deref(), Some("에이"));
        assert!(korean.link.starts_with("https://ko.wikipedia.org/wiki/%"));
        assert_eq!(brighton.people[1].korean, None);
        let requests = stub.requests.lock().unwrap();
        assert_eq!(requests.len(), 2);
        assert!(requests[0].contains("(https://example.com)"));
        assert!(requests[0].contains("titles=Everton+F.C.%7CBrighton+%26+Hove"));
    }

    #[tokio::test]
    async fn an_opponent_is_a_mens_first_team_with_a_squad() {
        let stub = Stub::start(|_| {
            let text = page("fs player", "[[Ann Boss]]");
            let pages = [
                found("RC Lens", 2, &text),
                found("RC Lens Féminin", 1, &text),
                found("Lens Museum", 3, "no squad"),
                found("Lens Town", 4, &text),
            ];
            (200, "", reply(&pages))
        });
        let source = source(&stub, Some("https://example.com"));
        let found = source.search("Lens\" intitle:x").await.unwrap();
        let names: Vec<_> = found.iter().map(|roster| roster.club.as_str()).collect();
        assert_eq!(names, ["RC Lens", "Lens Town"]);
        let requests = stub.requests.lock().unwrap();
        assert!(requests[0].contains("gsrsearch=Lens++intitle+x+football"));
    }

    #[tokio::test]
    async fn a_busy_server_is_left_alone_and_nothing_is_sent_without_a_contact() {
        let stub = Stub::start(|_| (429, "Retry-After: 100\r\n", String::new()));
        let (mut status, reporter) = Status::new(Arc::new(Silent));
        let busy = Wikipedia {
            status: reporter,
            ..source(&stub, Some("https://example.com"))
        };
        for _ in 0..2 {
            assert_eq!(busy.search("Lens").await, Err(WebFailure::Busy));
        }
        status.collect();
        assert_eq!(status.wikipedia_requests, 1);
        assert_eq!(stub.requests.lock().unwrap().len(), 1);
        for contact in [None, Some(" "), Some("a\nb: c")] {
            let result = source(&stub, contact).clubs(clubs(&["everton"])).await;
            assert_eq!(result, [Err(WebFailure::NotConfigured)]);
        }
        assert_eq!(stub.requests.lock().unwrap().len(), 1);
    }

    /// Repeats the coverage check in `docs/research/roster-providers.md` with the real pages.
    #[tokio::test]
    #[ignore = "sends requests to Wikipedia"]
    async fn every_club_page_gives_a_squad_and_a_manager() {
        use super::super::{config, match_sheet::MatchSheets};
        use crate::app::rosters::Sheets;
        let contact = config::load().unwrap().wikipedia_contact;
        let (_, reporter) = Status::new(Arc::new(Silent));
        let source = Wikipedia::new(Web::new(), contact.as_deref(), reporter);
        let all: Vec<_> = crate::domain::clubs::CLUBS.iter().collect();
        let mut rosters = Vec::new();
        for pair in all.chunks(2) {
            let fetched = source.clubs(pair.to_vec()).await;
            let fetched = fetched.into_iter().map(|roster| roster.unwrap()).collect();
            rosters.extend(source.with_korean(fetched).await);
            tokio::time::sleep(Duration::from_secs(1)).await;
        }
        for roster in &rosters {
            let korean = roster.people.iter().filter(|p| p.korean.is_some()).count();
            let manager = &roster.people.last().unwrap().name;
            println!(
                "{}: {} people, {korean} Korean, {manager}",
                roster.club,
                roster.people.len()
            );
        }
        let folder = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/archive/prototype/data/epl-0000/input-text"
        );
        for file in std::fs::read_dir(folder).unwrap() {
            for sheet in MatchSheets.read(&file.unwrap().path()).unwrap() {
                let is_it = |roster: &&ClubRoster| {
                    sheet.club == roster.club || sheet.spoken.contains(&roster.club)
                };
                let roster = rosters.iter().find(is_it).unwrap();
                let has = |name: &str| roster.people.iter().any(|person| person.name == name);
                let missing = sheet.people.iter().filter(|person| !has(&person.name));
                let missing: Vec<_> = missing.map(|person| &person.name).collect();
                println!(
                    "{}: {} on the sheet, missing {missing:?}",
                    roster.club,
                    sheet.people.len()
                );
            }
        }
        for name in ["Lens", "Wrexham", "Viking", "Real Madrid"] {
            let found = source.search(name).await.unwrap();
            let names: Vec<_> = found.iter().map(|roster| &roster.club).collect();
            println!("{name}: {names:?}");
        }
    }
}
