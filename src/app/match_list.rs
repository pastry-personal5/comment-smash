//! The day's matches for Match setup, and the match the viewer chose.

use std::path::PathBuf;
use std::sync::Arc;

use jiff::civil::Date;
use jiff::tz::TimeZone;
use jiff::{Timestamp, ToSpan};

use super::connection::Key;
use super::rosters::Sheet;
use super::session::Pending;
use crate::domain::clubs::Side;
use crate::domain::matches::{Match, sort, suggested};
use crate::domain::roster::ClubRoster;
use crate::domain::web::WebFailure;

/// Where a competition is listed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Region {
    /// The Premier League and both domestic cups.
    England,
    /// The European competitions.
    World,
}

pub trait MatchSource: Send + Sync {
    /// The matches with a Premier League club on a date in the UK, without any score.
    fn matches(&self, date: Date, region: Region) -> Pending<Result<Vec<Match>, WebFailure>>;

    /// Uses this key from the next request on.
    fn set_key(&self, key: Option<&Key>);
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Day {
    pub matches: Vec<Match>,
    /// Nothing was left today, so these are tomorrow's.
    pub is_tomorrow: bool,
    /// Some matches could not be loaded.
    pub is_partial: bool,
}

/// The clubs of a session.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Choice {
    pub home: Side,
    pub away: Side,
    /// `None` if the clubs were chosen by hand.
    pub game: Option<Match>,
    /// The match sheet the clubs came from.
    pub sheet: Option<Arc<Sheet>>,
}

impl Choice {
    pub fn from_game(game: &Match) -> Self {
        Self {
            home: game.home.clone(),
            away: game.away.clone(),
            game: Some(game.clone()),
            sheet: None,
        }
    }

    pub fn name(&self) -> String {
        format!("{} – {}", self.home.name(), self.away.name())
    }
}

/// The answer to one [`Request`].
#[derive(Debug, Clone)]
pub struct Loaded {
    attempt: u32,
    result: Result<Day, WebFailure>,
}

type Request = Pending<Loaded>;

pub struct MatchList {
    source: Arc<dyn MatchSource>,
    /// Counts requests, so a late answer to an older one is ignored.
    attempt: u32,
    /// The UK date of the newest request.
    asked: Option<Date>,
    pub is_loading: bool,
    pub day: Option<Day>,
    /// Why the newest request failed. An older list can still be there.
    pub failure: Option<WebFailure>,
    pub choice: Option<Choice>,
    /// The viewer chose a match, or no match, so the list must not.
    is_chosen: bool,
    /// The clubs used last.
    pub last: Option<(Side, Side)>,
    /// The match sheet they came from.
    pub last_sheet: Option<PathBuf>,
}

impl MatchList {
    pub fn new(source: Arc<dyn MatchSource>, last: Option<(Side, Side)>) -> Self {
        Self {
            source,
            attempt: 0,
            asked: None,
            is_loading: false,
            day: None,
            failure: None,
            choice: None,
            is_chosen: false,
            last,
            last_sheet: None,
        }
    }

    /// Asks for the list, unless that was already done on this date in the UK.
    pub fn open(&mut self, now: Timestamp) -> Option<Request> {
        (self.asked != Some(uk_date(now))).then(|| self.refresh(now))
    }

    pub fn refresh(&mut self, now: Timestamp) -> Request {
        let today = uk_date(now);
        if self.asked != Some(today) {
            self.day = None;
        }
        self.asked = Some(today);
        self.attempt += 1;
        self.is_loading = true;
        self.failure = None;
        let (source, attempt) = (self.source.clone(), self.attempt);
        Box::pin(async move {
            let result = load(&*source, today, now).await;
            Loaded { attempt, result }
        })
    }

    /// Uses another key, and asks again the next time the list is opened.
    pub fn set_key(&mut self, key: Option<&Key>) {
        self.source.set_key(key);
        self.asked = None;
        self.attempt += 1;
        self.is_loading = false;
        self.failure = None;
    }

    /// During a session the match is fixed, so the list selects none.
    pub fn loaded(&mut self, Loaded { attempt, result }: Loaded, now: Timestamp, is_running: bool) {
        if attempt != self.attempt {
            return;
        }
        self.is_loading = false;
        let day = match result {
            Ok(day) => day,
            Err(failure) => {
                self.failure = Some(failure);
                return;
            }
        };
        if !self.is_chosen && !is_running {
            let game = suggested(&day.matches, self.last.as_ref(), now.as_second());
            self.choice = game.map(Choice::from_game);
        } else if let Some(game) = self.choice.as_mut().and_then(|choice| choice.game.as_mut())
            && let Some(newer) = day.matches.iter().find(|newer| newer.id == game.id)
        {
            *game = newer.clone();
        }
        self.day = Some(day);
    }

    /// The row below or above the chosen one. `Some(None)` is the first row, **No match**. If the
    /// list does not show the choice, this is its first or last row.
    pub fn step(&self, is_down: bool) -> Option<Option<String>> {
        let matches = self.day.as_ref().map_or(&[][..], |day| &day.matches);
        let game = |at: usize| matches.get(at).map(|game| Some(game.id.clone()));
        let Some(choice) = &self.choice else {
            return game(0).filter(|_| is_down);
        };
        let chosen = choice.game.as_ref();
        let chosen = chosen.and_then(|game| matches.iter().position(|other| other.id == game.id));
        match chosen {
            Some(at) if is_down => game(at + 1),
            Some(0) => Some(None),
            Some(at) => game(at - 1),
            None if is_down => game(0),
            None => Some(matches.last().map(|game| game.id.clone())),
        }
    }

    /// The viewer's own choice. `None` is **No match**.
    pub fn choose(&mut self, choice: Option<Choice>) {
        self.is_chosen = true;
        self.choice = choice;
        self.note_used();
    }

    /// The match sheet to read again, because the list selected the clubs used last.
    pub fn sheet_to_restore(&self) -> Option<PathBuf> {
        let choice = self.choice.as_ref().filter(|_| !self.is_chosen)?;
        let (home, away) = self.last.as_ref()?;
        let is_same = choice.sheet.is_none() && (&choice.home, &choice.away) == (home, away);
        self.last_sheet.clone().filter(|_| is_same)
    }

    /// Uses the clubs of a match sheet, and their match if the list has it.
    pub fn choose_sheet(&mut self, sheet: Sheet) {
        let side = |roster: &ClubRoster| {
            let club = roster.known_club();
            club.map_or_else(|| Side::Other(roster.club.clone()), Side::Club)
        };
        let [home, away] = sheet.clubs.each_ref().map(side);
        let day = self.day.as_ref();
        let game = day.and_then(|day| {
            day.matches
                .iter()
                .find(|game| game.is_between(&home, &away))
        });
        self.choose(Some(Choice {
            game: game.cloned(),
            home,
            away,
            sheet: Some(Arc::new(sheet)),
        }));
    }

    /// Remembers the clubs, to offer them another time.
    pub fn note_used(&mut self) {
        if let Some(choice) = &self.choice {
            self.last = Some((choice.home.clone(), choice.away.clone()));
            self.last_sheet = choice.sheet.as_ref().map(|sheet| sheet.path.clone());
        }
    }
}

pub fn uk_date(now: Timestamp) -> Date {
    // The zone comes with macOS. Without it, UTC is at most an hour away.
    let london = TimeZone::get("Europe/London").unwrap_or(TimeZone::UTC);
    now.to_zoned(london).date()
}

async fn load(source: &dyn MatchSource, today: Date, now: Timestamp) -> Result<Day, WebFailure> {
    let now = now.as_second();
    let first = on(source, today).await;
    let left = |day: &Day| day.matches.iter().any(|m| !m.status(now).is_over());
    match &first {
        Ok(day) if !left(day) => {}
        _ => return first,
    }
    let Ok(tomorrow) = today.checked_add(1.day()) else {
        return first;
    };
    let today = first?;
    match on(source, tomorrow).await {
        // Say so if some of today's could be missing.
        Ok(day) if !day.matches.is_empty() || today.matches.is_empty() => Ok(Day {
            is_tomorrow: !day.matches.is_empty(),
            is_partial: day.is_partial || today.is_partial,
            matches: day.matches,
        }),
        Ok(_) => Ok(today),
        Err(failure) if today.matches.is_empty() => Err(failure),
        Err(_) => Ok(Day {
            is_partial: true,
            ..today
        }),
    }
}

/// The matches of one date. Fails only if neither request worked.
async fn on(source: &dyn MatchSource, date: Date) -> Result<Day, WebFailure> {
    let england = source.matches(date, Region::England).await;
    let world = match &england {
        Err(failure) if failure.is_lasting() => return Err(*failure),
        _ => source.matches(date, Region::World).await,
    };
    let is_partial = england.is_err() || world.is_err();
    let mut matches = match (england, world) {
        (Err(failure), Err(_)) => return Err(failure),
        (england, world) => [england.unwrap_or_default(), world.unwrap_or_default()].concat(),
    };
    sort(&mut matches);
    Ok(Day {
        matches,
        is_tomorrow: false,
        is_partial,
    })
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use crate::domain::matches::tests::game;
    use crate::domain::matches::{Competition, MatchState};
    use std::sync::Mutex;

    type Answer = (&'static str, Region, Result<Vec<Match>, WebFailure>);

    /// Gives each date and region its scripted answer, and an empty list for the rest.
    #[derive(Default)]
    pub struct Script {
        pub answers: Vec<Answer>,
        pub asked: Mutex<Vec<(String, Region)>>,
    }

    impl MatchSource for Script {
        fn matches(&self, date: Date, region: Region) -> Pending<Result<Vec<Match>, WebFailure>> {
            let date = date.to_string();
            let answer = self
                .answers
                .iter()
                .find(|(d, r, _)| *d == date && *r == region)
                .map_or(Ok(Vec::new()), |(_, _, answer)| answer.clone());
            self.asked.lock().unwrap().push((date, region));
            Box::pin(async move { answer })
        }

        fn set_key(&self, _: Option<&Key>) {}
    }

    fn at(time: &str) -> Timestamp {
        time.parse().unwrap()
    }

    fn league(id: &str, clubs: [&str; 2], kickoff: &str) -> Match {
        let kickoff = at(kickoff).as_second();
        game(id, Competition::PremierLeague, clubs, kickoff)
    }

    fn list(answers: Vec<Answer>) -> MatchList {
        let source = Script {
            answers,
            ..Script::default()
        };
        MatchList::new(Arc::new(source), None)
    }

    async fn open(list: &mut MatchList, now: &str) {
        let answer = list.open(at(now)).expect("nothing was asked").await;
        list.loaded(answer, at(now), false);
    }

    fn ids(list: &MatchList) -> String {
        let day = list.day.as_ref().unwrap();
        day.matches.iter().map(|m| m.id.as_str()).collect()
    }

    #[test]
    fn the_date_is_the_one_in_the_uk() {
        // British Summer Time is an hour ahead of UTC.
        assert_eq!(
            uk_date(at("2026-08-31T23:30:00Z")).to_string(),
            "2026-09-01"
        );
        assert_eq!(
            uk_date(at("2026-12-31T23:30:00Z")).to_string(),
            "2026-12-31"
        );
    }

    #[tokio::test]
    async fn a_day_is_asked_for_once_and_covers_both_regions() {
        let arsenal = league("a", ["arsenal", "ipswich-town"], "2027-01-02T15:00:00Z");
        let mut europe = league("b", ["x", "liverpool"], "2027-01-02T12:00:00Z");
        europe.competition = Competition::ChampionsLeague;
        let mut list = list(vec![
            ("2027-01-02", Region::England, Ok(vec![arsenal])),
            ("2027-01-02", Region::World, Ok(vec![europe])),
        ]);
        open(&mut list, "2027-01-02T09:00:00Z").await;
        assert_eq!(ids(&list), "ab");
        let day = list.day.as_ref().unwrap();
        assert!(!day.is_tomorrow && !day.is_partial);
        assert!(list.open(at("2027-01-02T23:59:00Z")).is_none());
        assert!(list.open(at("2027-01-03T00:00:00Z")).is_some());
        assert!(list.day.is_none());
    }

    #[tokio::test]
    async fn tomorrow_is_shown_once_nothing_is_left_today() {
        let mut off = league("a", ["arsenal", "everton"], "2027-01-02T20:00:00Z");
        off.state = MatchState::Postponed;
        let done = league("b", ["chelsea", "fulham"], "2027-01-02T12:00:00Z");
        let next = league("c", ["leeds-united", "brentford"], "2027-01-03T14:00:00Z");
        let mut list = list(vec![
            ("2027-01-02", Region::England, Ok(vec![off, done])),
            ("2027-01-03", Region::England, Ok(vec![next])),
        ]);
        open(&mut list, "2027-01-02T13:00:00Z").await;
        assert_eq!(ids(&list), "ba");
        let answer = list.refresh(at("2027-01-02T18:00:00Z")).await;
        list.loaded(answer, at("2027-01-02T18:00:00Z"), false);
        assert_eq!(ids(&list), "c");
        assert!(list.day.as_ref().unwrap().is_tomorrow);
    }

    #[tokio::test]
    async fn half_a_list_is_shown_and_marked() {
        let game = league("a", ["arsenal", "everton"], "2027-01-02T20:00:00Z");
        let mut half = list(vec![
            ("2027-01-02", Region::England, Ok(vec![game])),
            ("2027-01-02", Region::World, Err(WebFailure::TimedOut)),
        ]);
        open(&mut half, "2027-01-02T13:00:00Z").await;
        assert_eq!(ids(&half), "a");
        assert!(half.day.as_ref().unwrap().is_partial);
        let mut none = list(vec![
            ("2027-01-02", Region::England, Err(WebFailure::Unreachable)),
            ("2027-01-02", Region::World, Err(WebFailure::Unreachable)),
        ]);
        open(&mut none, "2027-01-02T13:00:00Z").await;
        assert_eq!(none.failure, Some(WebFailure::Unreachable));
        assert!(none.day.is_none() && !none.is_loading);
        // It is not asked again by itself.
        assert!(none.open(at("2027-01-02T14:00:00Z")).is_none());
    }

    #[tokio::test]
    async fn a_refused_key_is_asked_only_once_until_it_changes() {
        let source = Arc::new(Script {
            answers: vec![("2027-01-02", Region::England, Err(WebFailure::KeyRefused))],
            ..Script::default()
        });
        let mut list = MatchList::new(source.clone(), None);
        open(&mut list, "2027-01-02T13:00:00Z").await;
        assert_eq!(list.failure, Some(WebFailure::KeyRefused));
        assert_eq!(source.asked.lock().unwrap().len(), 1);
        list.set_key(Key::new("new").as_ref());
        assert!(list.failure.is_none());
        assert!(list.open(at("2027-01-02T13:01:00Z")).is_some());
    }

    #[tokio::test]
    async fn a_late_list_never_changes_the_viewers_choice() {
        let near = league("a", ["arsenal", "everton"], "2027-01-02T15:00:00Z");
        let now = "2027-01-02T14:30:00Z";
        let answers = vec![("2027-01-02", Region::England, Ok(vec![near.clone()]))];
        let mut untouched = list(answers.clone());
        open(&mut untouched, now).await;
        assert_eq!(untouched.choice, Some(Choice::from_game(&near)));

        let mut during_session = list(answers.clone());
        let request = during_session.open(at(now)).unwrap();
        during_session.loaded(request.await, at(now), true);
        assert!(during_session.day.is_some() && during_session.choice.is_none());

        let by_hand = league("", ["chelsea", "fulham"], now);
        for choice in [
            None,
            Some(Choice {
                game: None,
                sheet: None,
                ..Choice::from_game(&by_hand)
            }),
        ] {
            let mut chosen = list(answers.clone());
            let request = chosen.open(at(now)).unwrap();
            chosen.choose(choice.clone());
            chosen.loaded(request.await, at(now), false);
            assert_eq!(chosen.choice, choice);
        }
    }

    #[tokio::test]
    async fn an_answer_to_an_older_request_is_ignored() {
        let mut list = list(vec![]);
        let now = at("2027-01-02T14:30:00Z");
        let old = list.open(now).unwrap();
        let new = list.refresh(now);
        list.loaded(old.await, now, false);
        assert!(list.is_loading && list.day.is_none());
        list.loaded(new.await, now, false);
        assert!(!list.is_loading && list.day.as_ref().unwrap().matches.is_empty());
    }

    #[tokio::test]
    async fn a_refresh_updates_the_chosen_match_and_keeps_the_old_list_if_it_fails() {
        let mut game = league("a", ["arsenal", "everton"], "2027-01-02T15:00:00Z");
        let now = at("2027-01-02T10:00:00Z");
        let mut list = list(vec![(
            "2027-01-02",
            Region::England,
            Ok(vec![game.clone()]),
        )]);
        list.choose(Some(Choice::from_game(&game)));
        game.kickoff += 3600;
        let answer = Loaded {
            attempt: list.attempt,
            result: Ok(Day {
                matches: vec![game.clone()],
                is_tomorrow: false,
                is_partial: false,
            }),
        };
        list.loaded(answer, now, false);
        assert_eq!(list.choice, Some(Choice::from_game(&game)));
        let failed = Loaded {
            attempt: list.attempt,
            result: Err(WebFailure::TimedOut),
        };
        list.loaded(failed, now, false);
        assert!(list.day.is_some() && list.failure.is_some());
        assert_eq!(list.last, Some((game.home, game.away)));
    }
}
