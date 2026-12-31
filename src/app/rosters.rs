//! Finds the squads of the chosen clubs. Nothing waits for it: a session can start at any time.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Instant;

use jiff::Timestamp;

use super::match_list::Choice;
use super::session::Pending;
use crate::domain::clubs::{Club, Side};
use crate::domain::match_info::{Lineup, are_usable};
use crate::domain::matches::Match;
use crate::domain::roster::{ClubRoster, MatchRoster, Role};
use crate::domain::web::WebFailure;

const FRESH: i64 = 24 * 60 * 60;

pub trait RosterSource: Send + Sync {
    /// The squads of these clubs in the same order, without Korean names.
    fn clubs(&self, clubs: Vec<&'static Club>) -> Pending<Vec<Result<ClubRoster, WebFailure>>>;

    /// The squads of clubs that could have this name, the likeliest first, without Korean names.
    fn search(&self, name: &str) -> Pending<Result<Vec<ClubRoster>, WebFailure>>;

    /// Adds the Korean names, or changes nothing if they cannot be fetched.
    fn with_korean(&self, rosters: Vec<ClubRoster>) -> Pending<Vec<ClubRoster>>;
}

pub trait RosterStore: Send + Sync {
    fn load(&self, club: &'static Club) -> Option<ClubRoster>;

    fn save(&self, club: &'static Club, roster: &ClubRoster) -> std::io::Result<()>;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SheetProblem {
    Unreadable,
    UnknownVersion,
    /// Without its name, manager or players.
    IncompleteTeam,
    SameTeam,
}

/// A match sheet the viewer picked. It is only read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sheet {
    pub path: PathBuf,
    pub clubs: [ClubRoster; 2],
}

pub trait Sheets: Send + Sync {
    /// Lets the viewer pick a file. Call it on the main thread.
    fn pick(&self) -> Pending<Option<PathBuf>>;

    fn read(&self, path: &Path) -> Result<[ClubRoster; 2], SheetProblem>;
}

/// What is known about one side of the match.
#[derive(Debug, Clone, Default)]
pub struct Squad {
    /// The squads that were found. Only opponents outside the league can have several.
    pub found: Vec<Arc<ClubRoster>>,
    /// The one in use.
    pub selected: Option<usize>,
    /// Why the newest request failed. An older copy can still be in use.
    pub failure: Option<WebFailure>,
}

impl Squad {
    fn one(roster: ClubRoster) -> Self {
        Self {
            found: vec![Arc::new(roster)],
            selected: Some(0),
            failure: None,
        }
    }

    pub fn roster(&self) -> Option<&ClubRoster> {
        self.selected.map(|index| &*self.found[index])
    }
}

/// The answer to one [`Request`].
#[derive(Debug, Clone)]
pub struct Loaded {
    attempt: u32,
    squads: [Squad; 2],
}

type Request = Pending<Loaded>;

pub struct Rosters {
    source: Arc<dyn RosterSource>,
    store: Arc<dyn RosterStore>,
    sides: Option<[Side; 2]>,
    /// The match sheet in use, which replaces both squads.
    sheet: Option<Arc<Sheet>>,
    /// Counts choices, so a late answer to an earlier one is ignored.
    attempt: u32,
    pub is_loading: bool,
    pub squads: [Squad; 2],
    /// The players of the match in the order of the clubs, once they are known.
    lineups: Option<[Lineup; 2]>,
    /// Grows with each lineup.
    revision: u32,
    /// Opponents outside the league, kept until the app quits.
    opponents: HashMap<String, Squad>,
}

impl Rosters {
    pub fn new(source: Arc<dyn RosterSource>, store: Arc<dyn RosterStore>) -> Self {
        Self {
            source,
            store,
            sides: None,
            sheet: None,
            attempt: 0,
            is_loading: false,
            squads: Default::default(),
            lineups: None,
            revision: 0,
            opponents: HashMap::new(),
        }
    }

    /// Finds the squads of these clubs, unless that was already done.
    pub fn follow(&mut self, choice: Option<&Choice>, now: Timestamp) -> Option<Request> {
        let sides = choice.map(|choice| [choice.home.clone(), choice.away.clone()]);
        let sheet = choice.and_then(|choice| choice.sheet.clone());
        if self.sides == sides && self.sheet == sheet {
            return None;
        }
        self.sides = sides;
        self.sheet = sheet;
        self.lineups = None;
        self.attempt += 1;
        self.is_loading = false;
        self.squads = match &self.sheet {
            Some(sheet) => sheet.clubs.clone().map(Squad::one),
            None => Default::default(),
        };
        self.load(false, now)
    }

    /// Fetches both squads again, however new they are.
    pub fn refresh(&mut self, now: Timestamp) -> Option<Request> {
        self.attempt += 1;
        self.load(true, now)
    }

    fn load(&mut self, must_fetch: bool, now: Timestamp) -> Option<Request> {
        let sides = self.sides.clone().filter(|_| self.sheet.is_none())?;
        self.is_loading = true;
        let attempt = self.attempt;
        let known = sides
            .each_ref()
            .map(|side| self.opponents.get(side.name()).cloned());
        let (source, store) = (self.source.clone(), self.store.clone());
        Some(Box::pin(async move {
            let squads = load(&*source, store, sides, known, must_fetch, now).await;
            Loaded { attempt, squads }
        }))
    }

    pub fn loaded(&mut self, Loaded { attempt, squads }: Loaded) {
        if attempt != self.attempt {
            return;
        }
        self.is_loading = false;
        self.squads = squads;
        self.remember();
    }

    fn remember(&mut self) {
        for (side, squad) in self.sides.iter().flatten().zip(&self.squads) {
            if let Side::Other(name) = side
                && squad.failure.is_none()
                && self.sheet.is_none()
            {
                self.opponents.insert(name.clone(), squad.clone());
            }
        }
    }

    /// Uses another of the clubs found for a side, or none of them.
    pub fn select(&mut self, side: usize, index: Option<usize>) -> Option<Request> {
        let squad = &mut self.squads[side];
        if self.is_loading || index.is_some_and(|index| index >= squad.found.len()) {
            return None;
        }
        squad.selected = index;
        self.remember();
        let index = index?;
        let squad = &self.squads[side];
        let is_known = squad.found[index].people.iter().any(|p| p.korean.is_some());
        if is_known {
            return None;
        }
        self.attempt += 1;
        self.is_loading = true;
        let (source, attempt) = (self.source.clone(), self.attempt);
        let (roster, mut squads) = ((*squad.found[index]).clone(), self.squads.clone());
        Some(Box::pin(async move {
            let mut rosters = source.with_korean(vec![roster]).await;
            if let Some(roster) = rosters.pop() {
                squads[side].found[index] = Arc::new(roster);
            }
            Loaded { attempt, squads }
        }))
    }

    /// Narrows the roster to the players of the match. Returns whether that changed anything.
    /// A match sheet is never changed.
    pub fn use_lineups(&mut self, game: &Match, lineups: &[Lineup; 2]) -> bool {
        let Some([home, away]) = self.sides.as_ref().filter(|_| self.sheet.is_none()) else {
            return false;
        };
        if !game.is_between(home, away) {
            return false;
        }
        // Clubs chosen by hand can be the other way round.
        let [first, second] = lineups;
        let ordered = if *home == game.home {
            [first, second]
        } else {
            [second, first]
        };
        if self
            .lineups
            .as_ref()
            .is_some_and(|used| used.each_ref() == ordered)
            || !are_usable(lineups)
        {
            return false;
        }
        self.lineups = Some(ordered.map(Clone::clone));
        self.revision += 1;
        true
    }

    pub fn has_lineups(&self) -> bool {
        self.lineups.is_some()
    }

    /// Both squads, if there are two, or their players in this match.
    pub fn roster(&self) -> Option<MatchRoster> {
        let mut roster = self.full()?;
        if let Some(lineups) = &self.lineups {
            let matched;
            (roster, matched) = roster.with_lineups(lineups);
            let players = roster.people().filter(|p| p.role == Role::Player).count();
            tracing::info!(
                revision = self.revision,
                matched,
                unmatched = players - matched,
                "lineup applied"
            );
        }
        roster.revision = self.revision;
        Some(roster)
    }

    pub fn is_ready(&self) -> bool {
        self.full().is_some()
    }

    /// Both squads, without looking at the lineups.
    pub fn full(&self) -> Option<MatchRoster> {
        let [home, away] = self.squads.each_ref().map(Squad::roster);
        MatchRoster::new(home?.clone(), away?.clone())
    }
}

async fn load(
    source: &dyn RosterSource,
    store: Arc<dyn RosterStore>,
    sides: [Side; 2],
    known: [Option<Squad>; 2],
    must_fetch: bool,
    now: Timestamp,
) -> [Squad; 2] {
    let started = Instant::now();
    let now = now.as_second();
    let clubs: Vec<_> = sides.iter().map(club).collect();
    let saved = {
        let (store, clubs) = (store.clone(), clubs.clone());
        let load = move || clubs.into_iter().map(|club| store.load(club?)).collect();
        let saved: Result<Vec<_>, _> = tokio::task::spawn_blocking(load).await;
        saved.unwrap_or_else(|_| vec![None, None])
    };
    let is_fresh = |roster: &Option<ClubRoster>| {
        let page = roster.as_ref().and_then(|roster| roster.source.as_ref());
        page.is_some_and(|page| (0..FRESH).contains(&(now - page.fetched)))
    };
    let mut squads = [Squad::default(), Squad::default()];
    // The side of each roster that still needs its Korean names.
    let mut fetched = Vec::new();
    let mut missing = Vec::new();
    for (side, roster) in saved.into_iter().enumerate() {
        let needs_fetch = must_fetch || !is_fresh(&roster);
        if let Some(roster) = roster {
            squads[side] = Squad::one(roster);
        }
        if let Some(club) = clubs[side].filter(|_| needs_fetch) {
            missing.push((side, club));
        }
    }
    if !missing.is_empty() {
        let wanted = missing.iter().map(|(_, club)| *club).collect();
        let results = source.clubs(wanted).await;
        for ((side, _), result) in missing.iter().zip(results) {
            match result {
                Ok(roster) => fetched.push((*side, roster)),
                Err(failure) => squads[*side].failure = Some(failure),
            }
        }
    }
    for (side, known) in known.into_iter().enumerate() {
        let Side::Other(name) = &sides[side] else {
            continue;
        };
        // With clubs found but none selected, the viewer said that none of them is right.
        let is_settled =
            |known: &Squad| !must_fetch || (known.selected.is_none() && !known.found.is_empty());
        if known.as_ref().is_some_and(is_settled) {
            squads[side] = known.unwrap_or_default();
            continue;
        }
        let known = known.unwrap_or_default();
        match source.search(name).await {
            Ok(found) => {
                // Fetching again keeps the club that the viewer chose.
                let is_used = |roster: &ClubRoster| {
                    known.roster().is_some_and(|used| used.club == roster.club)
                };
                let selected = found.iter().position(is_used).unwrap_or(0);
                fetched.extend(found.get(selected).map(|roster| (side, roster.clone())));
                squads[side] = Squad {
                    selected: (!found.is_empty()).then_some(selected),
                    found: found.into_iter().map(Arc::new).collect(),
                    failure: None,
                };
            }
            Err(failure) => {
                squads[side] = Squad {
                    failure: Some(failure),
                    ..known
                };
            }
        }
    }
    if !fetched.is_empty() {
        let (owners, rosters): (Vec<_>, Vec<_>) = fetched.into_iter().unzip();
        let rosters = source.with_korean(rosters).await;
        for (side, roster) in owners.into_iter().zip(rosters) {
            let Some(club) = clubs[side] else {
                let selected = squads[side].selected.unwrap_or(0);
                squads[side].found[selected] = Arc::new(roster);
                continue;
            };
            squads[side] = Squad::one(roster.clone());
            let store = store.clone();
            let save = move || store.save(club, &roster);
            if !matches!(tokio::task::spawn_blocking(save).await, Ok(Ok(()))) {
                tracing::error!(club = club.id, "roster not saved");
            }
        }
    }
    for (side, squad) in squads.iter().enumerate() {
        let page = squad.roster().and_then(|roster| roster.source.as_ref());
        tracing::info!(
            club = clubs[side].map_or("other", |club| club.id),
            origin = match page {
                None => "none",
                Some(page) if page.fetched >= now => "Wikipedia",
                Some(_) => "store",
            },
            duration_ms = started.elapsed().as_millis() as u64,
            result = squad
                .failure
                .map_or("Ok".into(), |failure| format!("{failure:?}")),
            "roster load"
        );
    }
    squads
}

fn club(side: &Side) -> Option<&'static Club> {
    match side {
        Side::Club(club) => Some(club),
        Side::Other(_) => None,
    }
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use crate::domain::clubs::by_id;
    use crate::domain::roster::Page;
    use crate::domain::roster::tests::{person, roster};
    use std::sync::Mutex;

    #[derive(Default)]
    pub struct Stub {
        pub asked: Mutex<Vec<String>>,
        pub failure: Mutex<Option<WebFailure>>,
        /// This club alone fails.
        broken: Mutex<Option<&'static str>>,
        saved: Mutex<HashMap<&'static str, ClubRoster>>,
        cannot_save: Mutex<bool>,
    }

    const NOW: i64 = 1_800_000_000;

    fn dated(club: &str, fetched: i64) -> ClubRoster {
        let mut roster = roster(club, vec![person("One Name", "", "")]);
        roster.source = Some(Page {
            title: club.into(),
            link: String::new(),
            revision: 1,
            fetched,
        });
        roster
    }

    impl RosterSource for Stub {
        fn clubs(&self, clubs: Vec<&'static Club>) -> Pending<Vec<Result<ClubRoster, WebFailure>>> {
            let ids: Vec<_> = clubs.iter().map(|club| club.id).collect();
            self.asked.lock().unwrap().push(ids.join(","));
            let failure = *self.failure.lock().unwrap();
            let broken = *self.broken.lock().unwrap();
            let rosters = clubs.into_iter().map(|club| {
                let broken = (broken == Some(club.id)).then_some(WebFailure::Unusable);
                failure.or(broken).map_or(Ok(dated(club.name, NOW)), Err)
            });
            let rosters = rosters.collect();
            Box::pin(async move { rosters })
        }

        fn search(&self, name: &str) -> Pending<Result<Vec<ClubRoster>, WebFailure>> {
            self.asked.lock().unwrap().push(format!("search {name}"));
            let found = match name {
                "Unknown" => Vec::new(),
                _ => ["First", "Second"].map(|n| dated(n, NOW)).to_vec(),
            };
            let failure = *self.failure.lock().unwrap();
            Box::pin(async move { failure.map_or(Ok(found), Err) })
        }

        fn with_korean(&self, mut rosters: Vec<ClubRoster>) -> Pending<Vec<ClubRoster>> {
            for roster in &mut rosters {
                roster.people[0].set_korean("한 이름".into(), String::new());
            }
            Box::pin(async move { rosters })
        }
    }

    impl RosterStore for Stub {
        fn load(&self, club: &'static Club) -> Option<ClubRoster> {
            self.saved.lock().unwrap().get(club.id).cloned()
        }

        fn save(&self, club: &'static Club, roster: &ClubRoster) -> std::io::Result<()> {
            if *self.cannot_save.lock().unwrap() {
                return Err(std::io::ErrorKind::StorageFull.into());
            }
            self.saved.lock().unwrap().insert(club.id, roster.clone());
            Ok(())
        }
    }

    impl Sheets for Stub {
        fn pick(&self) -> Pending<Option<PathBuf>> {
            Box::pin(async { None })
        }

        fn read(&self, _: &Path) -> Result<[ClubRoster; 2], SheetProblem> {
            Err(SheetProblem::Unreadable)
        }
    }

    fn choice(home: &str, away: &str) -> Choice {
        let side = |id: &str| by_id(id).map_or_else(|| Side::Other(id.into()), Side::Club);
        Choice {
            home: side(home),
            away: side(away),
            game: None,
            sheet: None,
        }
    }

    fn at(second: i64) -> Timestamp {
        Timestamp::from_second(second).unwrap()
    }

    fn library() -> (Arc<Stub>, Rosters) {
        let stub = Arc::new(Stub::default());
        (stub.clone(), Rosters::new(stub.clone(), stub))
    }

    async fn follow(rosters: &mut Rosters, home: &str, away: &str, now: i64) {
        if let Some(request) = rosters.follow(Some(&choice(home, away)), at(now)) {
            rosters.loaded(request.await);
        }
    }

    fn asked(stub: &Stub) -> Vec<String> {
        std::mem::take(&mut stub.asked.lock().unwrap())
    }

    #[tokio::test]
    async fn copies_are_fetched_again_after_a_day_or_on_request() {
        let (stub, mut rosters) = library();
        follow(&mut rosters, "arsenal", "everton", NOW).await;
        assert_eq!(asked(&stub), ["arsenal,everton"]);
        let people = rosters.roster().unwrap();
        assert!(people.people().all(|person| person.korean.is_some()));
        follow(&mut rosters, "arsenal", "chelsea", NOW + FRESH - 1).await;
        assert_eq!(asked(&stub), ["chelsea"]);
        // A clock that went back does not make a copy last longer.
        follow(&mut rosters, "arsenal", "everton", NOW - 1).await;
        assert_eq!(asked(&stub), ["arsenal,everton"]);
        follow(&mut rosters, "chelsea", "everton", NOW + FRESH).await;
        assert_eq!(asked(&stub), ["chelsea,everton"]);
        let request = rosters.refresh(at(NOW)).unwrap();
        rosters.loaded(request.await);
        assert_eq!(asked(&stub), ["chelsea,everton"]);
    }

    #[tokio::test]
    async fn a_failed_fetch_uses_the_older_copy_if_there_is_one() {
        let (stub, mut rosters) = library();
        follow(&mut rosters, "arsenal", "everton", NOW).await;
        *stub.failure.lock().unwrap() = Some(WebFailure::TimedOut);
        follow(&mut rosters, "arsenal", "chelsea", NOW + FRESH).await;
        assert_eq!(rosters.squads[0].failure, Some(WebFailure::TimedOut));
        assert!(rosters.squads[0].roster().is_some());
        assert_eq!(rosters.squads[1].failure, Some(WebFailure::TimedOut));
        assert!(rosters.squads[1].roster().is_none());
        assert_eq!(rosters.roster(), None);

        *stub.failure.lock().unwrap() = None;
        *stub.broken.lock().unwrap() = Some("fulham");
        *stub.cannot_save.lock().unwrap() = true;
        follow(&mut rosters, "fulham", "brentford", NOW).await;
        assert_eq!(rosters.squads[0].failure, Some(WebFailure::Unusable));
        assert!(rosters.squads[1].roster().is_some(), "used without a copy");
    }

    #[tokio::test]
    async fn a_late_reply_after_a_new_choice_is_ignored() {
        let (_, mut rosters) = library();
        let late = rosters.follow(Some(&choice("arsenal", "everton")), at(NOW));
        let newer = rosters.follow(Some(&choice("chelsea", "fulham")), at(NOW));
        rosters.loaded(late.unwrap().await);
        assert!(rosters.is_loading && rosters.roster().is_none());
        rosters.loaded(newer.unwrap().await);
        let clubs = rosters.roster().unwrap().clubs.map(|club| club.club);
        assert_eq!(clubs, ["Chelsea", "Fulham"]);
        assert!(rosters.follow(None, at(NOW)).is_none());
        assert!(rosters.roster().is_none());
    }

    #[tokio::test]
    async fn an_opponent_can_be_changed_and_is_remembered() {
        let (stub, mut rosters) = library();
        follow(&mut rosters, "arsenal", "Lens", NOW).await;
        assert_eq!(asked(&stub), ["arsenal", "search Lens"]);
        assert_eq!(rosters.squads[1].roster().unwrap().club, "First");
        let request = rosters.select(1, Some(1)).unwrap();
        rosters.loaded(request.await);
        let second = rosters.squads[1].roster().unwrap();
        assert_eq!(second.club, "Second");
        assert!(second.people[0].korean.is_some());
        follow(&mut rosters, "arsenal", "everton", NOW).await;
        follow(&mut rosters, "arsenal", "Lens", NOW).await;
        assert_eq!(asked(&stub), ["everton"]);
        assert_eq!(rosters.squads[1].roster().unwrap().club, "Second");
        assert!(rosters.select(1, None).is_none());
        assert!(rosters.roster().is_none());
        assert_eq!(rosters.squads[1].found.len(), 2);
        // Only clubs of the league are saved.
        assert_eq!(stub.saved.lock().unwrap().len(), 2);
        follow(&mut rosters, "arsenal", "Unknown", NOW).await;
        assert!(rosters.squads[1].found.is_empty() && rosters.squads[1].failure.is_none());
    }

    #[tokio::test]
    async fn fetching_an_opponent_again_keeps_the_choice_and_the_older_copy() {
        async fn refresh(rosters: &mut Rosters) {
            let request = rosters.refresh(at(NOW)).unwrap();
            rosters.loaded(request.await);
        }
        let (stub, mut rosters) = library();
        follow(&mut rosters, "arsenal", "Lens", NOW).await;
        let request = rosters.select(1, Some(1)).unwrap();
        rosters.loaded(request.await);
        asked(&stub);
        refresh(&mut rosters).await;
        assert_eq!(asked(&stub), ["arsenal", "search Lens"]);
        let second = rosters.squads[1].roster().unwrap();
        assert_eq!(second.club, "Second");
        assert!(second.people[0].korean.is_some());

        *stub.failure.lock().unwrap() = Some(WebFailure::TimedOut);
        refresh(&mut rosters).await;
        assert_eq!(rosters.squads[1].failure, Some(WebFailure::TimedOut));
        assert_eq!(rosters.squads[1].roster().unwrap().club, "Second");
        *stub.failure.lock().unwrap() = None;

        // A club that was not found is searched for again, but “None of these” stays.
        follow(&mut rosters, "arsenal", "Unknown", NOW).await;
        asked(&stub);
        refresh(&mut rosters).await;
        assert_eq!(asked(&stub), ["arsenal", "search Unknown"]);
        follow(&mut rosters, "arsenal", "Lens", NOW).await;
        rosters.select(1, None);
        asked(&stub);
        refresh(&mut rosters).await;
        assert_eq!(asked(&stub), ["arsenal"]);
    }

    #[tokio::test]
    async fn a_match_sheet_replaces_both_squads_without_a_request() {
        let (stub, mut rosters) = library();
        let clubs = ["Arsenal", "Everton"].map(|name| roster(name, Vec::new()));
        let path = PathBuf::from("sheet.yaml");
        let sheet = Some(Arc::new(Sheet { path, clubs }));
        let choice = Choice {
            sheet,
            ..choice("arsenal", "everton")
        };
        assert!(rosters.follow(Some(&choice), at(NOW)).is_none());
        assert!(rosters.roster().is_some());
        assert!(rosters.refresh(at(NOW)).is_none());
        assert!(asked(&stub).is_empty());
    }

    #[tokio::test]
    async fn a_usable_lineup_of_the_same_clubs_narrows_the_roster() {
        use crate::domain::matches::{Competition, tests::game};
        let mut rosters = Rosters::new(Arc::new(Stub::default()), Arc::new(Stub::default()));
        let now = Timestamp::from_second(NOW).unwrap();
        let choice = choice("arsenal", "everton");
        let request = rosters.follow(Some(&choice), now).unwrap();
        rosters.loaded(request.await);
        let lineup = |club: &str| Lineup {
            formation: None,
            rows: vec![(0..11).map(|n| format!("{club} {n}")).collect()],
            substitutes: Vec::new(),
        };
        let lineups = [lineup("Everton"), lineup("Arsenal")];
        let game = |clubs| game("1", Competition::PremierLeague, clubs, NOW);
        let same = game(["everton", "arsenal"]);
        assert!(!rosters.use_lineups(&game(["arsenal", "chelsea"]), &lineups));
        let mut short = lineups.clone();
        short[0].rows[0].pop();
        assert!(!rosters.use_lineups(&same, &short));
        assert_eq!(rosters.roster().unwrap().revision, 0);

        assert!(rosters.use_lineups(&same, &lineups));
        assert!(!rosters.use_lineups(&same, &lineups), "nothing new");
        let roster = rosters.roster().unwrap();
        assert_eq!(roster.revision, 1);
        assert_eq!(roster.clubs[0].club, "Arsenal");
        assert_eq!(roster.clubs[0].people[0].name, "Arsenal 0");
        // A squad without a lineup stays as it was.
        assert_eq!(
            rosters.squads[0].roster().unwrap().people[0].name,
            "One Name"
        );

        rosters.follow(None, now);
        let _ = rosters.follow(Some(&choice), now);
        assert!(!rosters.has_lineups());
    }
}
