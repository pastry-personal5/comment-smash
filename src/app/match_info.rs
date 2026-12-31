//! Follows the chosen match for Info. It knows nothing about sessions, captions or rosters.

use std::sync::Arc;
use std::time::Duration;

use jiff::Timestamp;
use jiff::civil::Date;

use super::live_text::MatchTimes;
use super::match_list::{Choice, uk_date};
use super::session::Pending;
use crate::domain::clubs::Club;
use crate::domain::match_info::{
    BACKGROUND_ITEMS, Delayed, Game, GameResult, Item, Lineup, MatchDetails, Observation, Phase,
    Progress, TableRow, Times, are_usable,
};
use crate::domain::matches::{Competition, Match, MatchStatus};
use crate::domain::web::WebFailure;

pub trait InfoSource: Send + Sync {
    /// The club's matches on a date in the UK, at home or away.
    fn find(
        &self,
        club: &'static Club,
        is_home: bool,
        date: Date,
    ) -> Pending<Result<Vec<Match>, WebFailure>>;

    /// Asks for one item about a match that this source listed or found.
    fn read(&self, id: &str, item: Item) -> Pending<Result<Reply, WebFailure>>;

    /// Requests left today, as the newest reply gave it.
    fn requests_left(&self) -> Option<u32>;
}

#[derive(Debug, Clone, PartialEq)]
pub enum Reply {
    State(Observation, MatchDetails),
    /// `None` before the source has them.
    Lineups(Option<[Lineup; 2]>),
    /// Empty for a competition without a table.
    Table(Vec<TableRow>),
    /// The newest result first.
    LastFive(usize, Vec<GameResult>),
    Meetings(Vec<Game>),
}

/// What the viewer may see of the match, with the times that belong to it.
#[derive(Debug, Clone, PartialEq)]
pub struct Shown {
    pub observation: Observation,
    pub times: Times,
    /// When it was received.
    pub at: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InfoProblem {
    /// The clubs do not play each other today.
    NoMatchToday,
    /// The source or its key failed. Lasting failures wait for the viewer or the next day.
    Failed(WebFailure),
}

/// The outcome of one request, for [`MatchInfo::received`].
#[derive(Debug, Clone)]
pub struct Received {
    attempt: u32,
    result: Result<Found, WebFailure>,
}

#[derive(Debug, Clone)]
enum Found {
    Match(Option<Box<Match>>),
    Item(Box<Reply>),
}

/// Everything about one match. It is dropped as a whole when the match changes.
#[derive(Default)]
struct Followed {
    game: Option<Match>,
    progress: Option<Progress>,
    details: Option<MatchDetails>,
    lineups: Option<[Lineup; 2]>,
    table: Option<Vec<TableRow>>,
    last_five: [Option<Vec<GameResult>>; 2],
    meetings: Option<Vec<Game>>,
    observations: Delayed<Shown>,
    /// The newest observation, which the viewer may not see yet.
    newest: Option<Phase>,
    times: Times,
    /// When the match was first seen to be over.
    over_since: Option<i64>,
    /// The match was seen before its end, so the viewer is following it.
    seen_before_end: bool,
    /// The viewer asked for the result.
    is_revealed: bool,
    problem: Option<InfoProblem>,
    /// No request is sent on this date in the UK after a lasting problem.
    blocked: Option<Date>,
}

impl Followed {
    /// Which of [`BACKGROUND_ITEMS`] are here.
    fn arrived(&self) -> [bool; BACKGROUND_ITEMS.len()] {
        [
            self.table.is_some(),
            self.last_five[0].is_some(),
            self.last_five[1].is_some(),
            self.meetings.is_some(),
        ]
    }

    /// Whether something that was asked for never came. Call it only between requests.
    fn lacks_an_answer(&self) -> bool {
        self.progress.as_ref().is_some_and(|progress| {
            let asked = self.arrived().into_iter().take(progress.background_asked);
            self.details.is_none() && progress.state_asked.is_some()
                || asked.into_iter().any(|arrived| !arrived)
        })
    }
}

pub struct MatchInfo {
    source: Arc<dyn InfoSource>,
    /// `None` while the switch is off or no match is chosen.
    choice: Option<Choice>,
    /// Counts matches and requests, so a late answer about an earlier match is ignored.
    attempt: u32,
    is_waiting: bool,
    followed: Followed,
}

impl MatchInfo {
    pub fn new(source: Arc<dyn InfoSource>) -> Self {
        Self {
            source,
            choice: None,
            attempt: 0,
            is_waiting: false,
            followed: Followed::default(),
        }
    }

    /// Follows this match, or nothing. Everything about an earlier match is forgotten.
    pub fn follow(&mut self, choice: Option<&Choice>) {
        if self.choice.as_ref() == choice {
            return;
        }
        let id = |choice: &Choice| choice.game.as_ref().map(|game| game.id.clone());
        let is_same = match (&self.choice, choice) {
            (Some(old), Some(new)) => id(old).is_some() && id(old) == id(new),
            _ => false,
        };
        self.choice = choice.cloned();
        let game = choice.and_then(|choice| choice.game.clone());
        if is_same {
            // The list was refreshed, and the kickoff can have moved.
            if let (Some(game), Some(progress)) = (&game, &mut self.followed.progress) {
                progress.kickoff = game.kickoff;
            }
            self.followed.game = game;
            return;
        }
        self.start_again();
        if let Some(game) = game {
            self.found(game);
        }
    }

    /// Asks again after a problem, such as with a new key.
    pub fn try_again(&mut self) {
        self.followed.problem = None;
        self.followed.blocked = None;
        let arrived = self.followed.arrived();
        if let Some(progress) = &mut self.followed.progress {
            // Ask again for what never came.
            // With a new key, only another reply tells how many requests are left.
            if self.followed.details.is_none() || self.source.requests_left().is_none() {
                progress.state_asked = None;
            }
            let missing = arrived.iter().position(|arrived| !arrived);
            progress.background_asked = missing.unwrap_or(arrived.len());
        }
    }

    fn start_again(&mut self) {
        self.attempt += 1;
        self.is_waiting = false;
        self.followed = Followed::default();
    }

    fn found(&mut self, game: Match) {
        self.followed.progress = Some(Progress {
            kickoff: game.kickoff,
            can_have_extra_time: game.competition != Competition::PremierLeague,
            phase: None,
            state_asked: None,
            lineups_asked: None,
            has_lineups: false,
            background_asked: 0,
            requests_left: None,
        });
        self.followed.game = Some(game);
    }

    /// The next request, if one is due. Call it about once a second.
    pub fn poll(&mut self, now: Timestamp) -> Option<Pending<Received>> {
        let choice = self.choice.as_ref()?;
        let today = uk_date(now);
        if self.is_waiting || self.followed.blocked == Some(today) {
            return None;
        }
        if self.followed.blocked.take().is_some() {
            self.followed.problem = None;
        }
        let (source, attempt) = (self.source.clone(), self.attempt);
        let Some(progress) = &mut self.followed.progress else {
            self.is_waiting = true;
            let choice = choice.clone();
            return Some(Box::pin(async move {
                let result = find(&*source, &choice, today).await;
                Received {
                    attempt,
                    result: result.map(|game| Found::Match(game.map(Box::new))),
                }
            }));
        };
        let wall = now.as_second();
        progress.requests_left = self.source.requests_left();
        let item = progress.due(wall)?;
        match item {
            Item::State => progress.state_asked = Some(wall),
            Item::Lineups => progress.lineups_asked = Some(wall),
            _ => progress.background_asked += 1,
        }
        let id = self.followed.game.as_ref()?.id.clone();
        self.is_waiting = true;
        Some(Box::pin(async move {
            let result = source.read(&id, item).await;
            Received {
                attempt,
                result: result.map(|reply| Found::Item(Box::new(reply))),
            }
        }))
    }

    /// `clock` never goes back. `now` is the time to show.
    pub fn received(&mut self, received: Received, clock: Duration, now: Timestamp) {
        if received.attempt != self.attempt {
            return;
        }
        self.is_waiting = false;
        let reply = match received.result {
            Ok(Found::Match(Some(game))) => {
                self.followed.problem = None;
                self.found(*game);
                return;
            }
            Ok(Found::Match(None)) => {
                self.followed.problem = Some(InfoProblem::NoMatchToday);
                self.followed.blocked = Some(uk_date(now));
                return;
            }
            Ok(Found::Item(reply)) => *reply,
            Err(failure) => {
                self.followed.problem = Some(InfoProblem::Failed(failure));
                // A search has no next scheduled request.
                if failure.is_lasting() || self.followed.progress.is_none() {
                    self.followed.blocked = Some(uk_date(now));
                }
                return;
            }
        };
        let followed = &mut self.followed;
        match reply {
            Reply::State(observation, details) => {
                let (phase, at) = (observation.phase, now.as_second());
                followed.times.observe(followed.newest, phase, at);
                followed.newest = Some(phase);
                followed.seen_before_end |= !phase.is_over();
                followed.over_since = followed.over_since.or(Some(at)).filter(|_| phase.is_over());
                if let Some(progress) = &mut followed.progress {
                    progress.phase = Some(phase);
                }
                followed.details = Some(details);
                let times = followed.times;
                let shown = Shown {
                    observation,
                    times,
                    at,
                };
                followed.observations.push(clock, shown);
            }
            Reply::Lineups(lineups) => {
                if let (Some(progress), Some(lineups)) = (&mut followed.progress, &lineups) {
                    progress.has_lineups = are_usable(lineups);
                }
                followed.lineups = lineups.or(followed.lineups.take());
            }
            Reply::Table(table) => followed.table = Some(table),
            Reply::LastFive(side, results) => followed.last_five[side] = Some(results),
            Reply::Meetings(games) => followed.meetings = Some(games),
        }
        // Without the problem, an item that never came would say “Loading…” for good.
        if !followed.lacks_an_answer() {
            followed.problem = None;
        }
    }

    /// Lets the viewer see what is old enough by now.
    pub fn advance(&mut self, clock: Duration, delay: Duration) {
        self.followed.observations.advance(clock, delay);
    }

    /// For live text, whose requests stop with the match. The viewer never sees these.
    pub fn times(&self) -> MatchTimes {
        MatchTimes {
            kickoff: self.followed.game.as_ref().map(|game| game.kickoff),
            over_since: self.followed.over_since,
        }
    }

    /// Whether to cover Info, because the match was already over when the viewer chose it.
    pub fn hides_result(&self, now: Timestamp) -> bool {
        let followed = &self.followed;
        if followed.is_revealed || followed.seen_before_end {
            return false;
        }
        let was_over = followed.newest.is_some_and(Phase::is_over);
        let game = followed.game.as_ref();
        // Until the match is found it could be over, and live text can come first.
        was_over || game.is_none_or(|game| game.status(now.as_second()) == MatchStatus::Finished)
    }

    pub fn reveal(&mut self) {
        self.followed.is_revealed = true;
    }

    pub fn choice(&self) -> Option<&Choice> {
        self.choice.as_ref()
    }

    pub fn game(&self) -> Option<&Match> {
        self.followed.game.as_ref()
    }

    pub fn shown(&self) -> Option<&Shown> {
        self.followed.observations.shown()
    }

    /// Whether there is something newer that the delay still holds back.
    pub fn is_holding_back(&self) -> bool {
        self.followed.observations.is_waiting()
    }

    pub fn details(&self) -> Option<&MatchDetails> {
        self.followed.details.as_ref()
    }

    pub fn lineups(&self) -> Option<&[Lineup; 2]> {
        self.followed.lineups.as_ref()
    }

    pub fn table(&self) -> Option<&[TableRow]> {
        self.followed.table.as_deref()
    }

    pub fn last_five(&self, side: usize) -> Option<&[GameResult]> {
        self.followed.last_five[side].as_deref()
    }

    pub fn meetings(&self) -> Option<&[Game]> {
        self.followed.meetings.as_deref()
    }

    pub fn problem(&self) -> Option<InfoProblem> {
        self.followed.problem
    }

    /// Whether the table and form are left out to keep requests for the match.
    pub fn skips_background(&self, now: Timestamp) -> bool {
        let progress = self.followed.progress.as_ref();
        progress.is_some_and(|progress| {
            progress.background_asked < BACKGROUND_ITEMS.len()
                && progress.skips_background(now.as_second())
        })
    }
}

/// Looks for the match between two clubs on one day, whichever of them is at home.
async fn find(
    source: &dyn InfoSource,
    choice: &Choice,
    today: Date,
) -> Result<Option<Match>, WebFailure> {
    use crate::domain::clubs::Side;
    let club = [&choice.home, &choice.away]
        .into_iter()
        .find_map(|side| match side {
            Side::Club(club) => Some(*club),
            Side::Other(_) => None,
        });
    let Some(club) = club else {
        return Ok(None);
    };
    for is_home in [true, false] {
        let games = source.find(club, is_home, today).await?;
        let game = games
            .into_iter()
            .find(|game| game.is_between(&choice.home, &choice.away));
        if game.is_some() {
            return Ok(game);
        }
    }
    Ok(None)
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use crate::domain::clubs::by_id;
    use crate::domain::matches::tests::game;
    use std::sync::Mutex;

    /// Answers from a script, and remembers what was asked.
    pub struct Stub {
        pub score: Mutex<Result<[u32; 2], WebFailure>>,
        pub phase: Mutex<Phase>,
        pub games: Vec<Match>,
        pub lineups: Option<[Lineup; 2]>,
        pub left: Mutex<Option<u32>>,
        pub asked: Mutex<Vec<String>>,
    }

    impl Default for Stub {
        fn default() -> Self {
            Self {
                score: Mutex::new(Ok([0, 0])),
                phase: Mutex::new(Phase::FirstHalf),
                games: Vec::new(),
                lineups: None,
                left: Mutex::new(Some(100)),
                asked: Mutex::default(),
            }
        }
    }

    impl InfoSource for Stub {
        fn find(
            &self,
            club: &'static Club,
            is_home: bool,
            date: Date,
        ) -> Pending<Result<Vec<Match>, WebFailure>> {
            let asked = format!("{} {is_home} {date}", club.id);
            self.asked.lock().unwrap().push(asked);
            let side = |game: &Match| {
                if is_home {
                    game.home.name() == club.name
                } else {
                    game.away.name() == club.name
                }
            };
            let games = self.games.iter().filter(|g| side(g)).cloned().collect();
            Box::pin(async move { Ok(games) })
        }

        fn read(&self, id: &str, item: Item) -> Pending<Result<Reply, WebFailure>> {
            self.asked.lock().unwrap().push(format!("{id} {item:?}"));
            let phase = *self.phase.lock().unwrap();
            let lineups = self.lineups.clone();
            let reply = self.score.lock().unwrap().map(|score| match item {
                Item::State => Reply::State(
                    Observation {
                        phase,
                        minute: None,
                        score: Some(score),
                        penalties: None,
                        events: Vec::new(),
                        statistics: Vec::new(),
                    },
                    MatchDetails {
                        competition: Competition::PremierLeague,
                        round: None,
                        venue: None,
                        referee: None,
                        weather: None,
                    },
                ),
                Item::Lineups => Reply::Lineups(lineups),
                Item::Table => Reply::Table(Vec::new()),
                Item::LastFive(side) => Reply::LastFive(side, Vec::new()),
                Item::Meetings => Reply::Meetings(Vec::new()),
            });
            Box::pin(async move { reply })
        }

        fn requests_left(&self) -> Option<u32> {
            *self.left.lock().unwrap()
        }
    }

    fn at(seconds: i64) -> Timestamp {
        "2027-01-02T15:00:00Z".parse::<Timestamp>().unwrap()
            + jiff::SignedDuration::from_secs(seconds)
    }

    fn arsenal_game(id: &str) -> Match {
        let clubs = ["arsenal", "ipswich-town"];
        game(id, Competition::PremierLeague, clubs, at(0).as_second())
    }

    /// Lets every request that is due at one moment go through.
    async fn run(info: &mut MatchInfo, seconds: i64) {
        let clock = Duration::from_secs(10_000 + seconds as u64);
        while let Some(request) = info.poll(at(seconds)) {
            let received = request.await;
            info.received(received, clock, at(seconds));
        }
    }

    fn score(info: &mut MatchInfo, seconds: i64, delay: u64) -> Option<[u32; 2]> {
        let clock = Duration::from_secs(10_000 + seconds as u64);
        info.advance(clock, Duration::from_secs(delay));
        info.shown().and_then(|shown| shown.observation.score)
    }

    #[tokio::test]
    async fn nothing_is_asked_without_a_match() {
        let stub = Arc::new(Stub::default());
        let mut info = MatchInfo::new(stub.clone());
        assert!(info.poll(at(0)).is_none());
        info.follow(Some(&Choice::from_game(&arsenal_game("1"))));
        info.follow(None);
        assert!(info.poll(at(0)).is_none());
        assert!(stub.asked.lock().unwrap().is_empty());
    }

    #[tokio::test]
    async fn a_goal_is_held_back_and_a_cancelled_one_goes_away() {
        let stub = Arc::new(Stub::default());
        let mut info = MatchInfo::new(stub.clone());
        info.follow(Some(&Choice::from_game(&arsenal_game("1"))));
        run(&mut info, 0).await;
        assert_eq!(score(&mut info, 0, 60), None);
        assert_eq!(score(&mut info, 60, 60), Some([0, 0]));
        *stub.score.lock().unwrap() = Ok([1, 0]);
        run(&mut info, 90).await;
        assert_eq!(score(&mut info, 149, 60), Some([0, 0]));
        assert!(info.is_holding_back());
        assert_eq!(score(&mut info, 150, 60), Some([1, 0]));
        *stub.score.lock().unwrap() = Ok([0, 0]);
        run(&mut info, 180).await;
        assert_eq!(score(&mut info, 200, 120), Some([1, 0]));
        assert_eq!(score(&mut info, 300, 120), Some([0, 0]));
        // One request for each item, and no second one for the table or form.
        let asked = stub.asked.lock().unwrap();
        let count = |item: &str| asked.iter().filter(|a| a.ends_with(item)).count();
        assert_eq!(
            (count("State"), count("Table"), count("Meetings")),
            (3, 1, 1)
        );
    }

    #[tokio::test]
    async fn the_result_of_a_match_that_was_over_waits_for_the_viewer() {
        let stub = Arc::new(Stub::default());
        let mut info = MatchInfo::new(stub.clone());
        info.follow(Some(&Choice::from_game(&arsenal_game("1"))));
        // The match was playing, so its end hides nothing.
        run(&mut info, 0).await;
        *stub.phase.lock().unwrap() = Phase::Finished;
        run(&mut info, 90).await;
        assert!(!info.hides_result(at(9000)));
        // Another one was over from the start.
        info.follow(Some(&Choice::from_game(&arsenal_game("2"))));
        assert!(!info.hides_result(at(100)), "the list says it is playing");
        run(&mut info, 100).await;
        assert!(info.hides_result(at(100)));
        info.reveal();
        assert!(!info.hides_result(at(100)));
        // The list alone tells it too, and a match not found yet could be over.
        info.follow(Some(&Choice::from_game(&arsenal_game("3"))));
        assert!(info.hides_result(at(9000)));
        info.follow(None);
        assert!(info.hides_result(at(9000)));
    }

    #[tokio::test]
    async fn a_late_reply_about_an_earlier_match_is_ignored() {
        let stub = Arc::new(Stub::default());
        let mut info = MatchInfo::new(stub.clone());
        info.follow(Some(&Choice::from_game(&arsenal_game("1"))));
        let late = info.poll(at(0)).unwrap();
        assert!(info.poll(at(0)).is_none(), "one request at a time");
        info.follow(Some(&Choice::from_game(&arsenal_game("2"))));
        let received = late.await;
        info.received(received, Duration::from_secs(10_000), at(0));
        assert!(info.details().is_none() && !info.is_holding_back());
        run(&mut info, 0).await;
        assert_eq!(info.game().unwrap().id, "2");
        assert!(info.details().is_some());
    }

    #[tokio::test]
    async fn clubs_chosen_by_hand_are_found_whoever_is_at_home() {
        let mut stub = Stub::default();
        stub.games.push(arsenal_game("7"));
        let stub = Arc::new(stub);
        let mut info = MatchInfo::new(stub.clone());
        let mut choice = Choice::from_game(&arsenal_game(""));
        choice.game = None;
        std::mem::swap(&mut choice.home, &mut choice.away);
        info.follow(Some(&choice));
        run(&mut info, 0).await;
        assert_eq!(info.game().unwrap().id, "7");
        let asked = stub.asked.lock().unwrap().clone();
        let expected = [
            "ipswich-town true 2027-01-02",
            "ipswich-town false 2027-01-02",
        ];
        assert_eq!(asked[..2], expected);
    }

    #[tokio::test]
    async fn no_match_today_is_asked_again_only_on_request_or_the_next_day() {
        let stub = Arc::new(Stub::default());
        let mut info = MatchInfo::new(stub.clone());
        let choice = Choice {
            home: crate::domain::clubs::Side::Club(by_id("arsenal").unwrap()),
            away: crate::domain::clubs::Side::Club(by_id("everton").unwrap()),
            game: None,
            sheet: None,
        };
        info.follow(Some(&choice));
        run(&mut info, 0).await;
        assert_eq!(info.problem(), Some(InfoProblem::NoMatchToday));
        run(&mut info, 3600).await;
        assert_eq!(stub.asked.lock().unwrap().len(), 2);
        info.try_again();
        run(&mut info, 3600).await;
        assert_eq!(stub.asked.lock().unwrap().len(), 4);
        run(&mut info, 9 * 3600).await;
        assert_eq!(stub.asked.lock().unwrap().len(), 6);
    }

    #[tokio::test]
    async fn a_used_up_quota_stops_requests_but_a_timeout_does_not() {
        let stub = Arc::new(Stub::default());
        let mut info = MatchInfo::new(stub.clone());
        info.follow(Some(&Choice::from_game(&arsenal_game("1"))));
        run(&mut info, 0).await;
        let before = stub.asked.lock().unwrap().len();
        *stub.score.lock().unwrap() = Err(WebFailure::TimedOut);
        run(&mut info, 90).await;
        assert_eq!(
            info.problem(),
            Some(InfoProblem::Failed(WebFailure::TimedOut))
        );
        *stub.score.lock().unwrap() = Err(WebFailure::QuotaUsedUp);
        run(&mut info, 180).await;
        run(&mut info, 270).await;
        assert_eq!(stub.asked.lock().unwrap().len(), before + 2);
        assert_eq!(
            score(&mut info, 270, 60),
            Some([0, 0]),
            "the old score stays"
        );
        *stub.score.lock().unwrap() = Ok([1, 0]);
        info.try_again();
        run(&mut info, 280).await;
        assert_eq!(info.problem(), None);
    }

    #[tokio::test]
    async fn a_missing_item_stays_a_problem_until_it_is_asked_for_again() {
        let stub = Arc::new(Stub::default());
        let mut info = MatchInfo::new(stub.clone());
        info.follow(Some(&Choice::from_game(&arsenal_game("1"))));
        // The state and lineups arrive, the table does not, and a form does.
        let answered = Ok([0, 0]);
        for reply in [answered, answered, Err(WebFailure::TimedOut), answered] {
            *stub.score.lock().unwrap() = reply;
            let received = info.poll(at(0)).unwrap().await;
            info.received(received, Duration::ZERO, at(0));
        }
        assert!(info.table().is_none() && info.last_five(0).is_some());
        let problem = InfoProblem::Failed(WebFailure::TimedOut);
        assert_eq!(info.problem(), Some(problem));
        info.try_again();
        run(&mut info, 1).await;
        assert!(info.table().is_some());
        assert_eq!(info.problem(), None);
    }

    #[tokio::test]
    async fn a_new_key_brings_what_the_old_one_left_out() {
        let stub = Arc::new(Stub::default());
        *stub.phase.lock().unwrap() = Phase::Finished;
        *stub.left.lock().unwrap() = Some(0);
        let mut info = MatchInfo::new(stub.clone());
        info.follow(Some(&Choice::from_game(&arsenal_game("1"))));
        run(&mut info, 9000).await;
        assert!(info.table().is_none());
        // Nothing is known about the new key until a reply arrives.
        *stub.left.lock().unwrap() = None;
        info.try_again();
        let received = info.poll(at(9001)).unwrap().await;
        info.received(received, Duration::ZERO, at(9001));
        *stub.left.lock().unwrap() = Some(100);
        run(&mut info, 9002).await;
        assert!(info.table().is_some());
    }

    #[tokio::test]
    async fn the_start_follows_the_delay_too() {
        let stub = Arc::new(Stub::default());
        *stub.phase.lock().unwrap() = Phase::NotStarted;
        let mut info = MatchInfo::new(stub.clone());
        info.follow(Some(&Choice::from_game(&arsenal_game("1"))));
        run(&mut info, 0).await;
        *stub.phase.lock().unwrap() = Phase::FirstHalf;
        run(&mut info, 90).await;
        score(&mut info, 100, 60);
        assert_eq!(info.shown().unwrap().times.started, None);
        score(&mut info, 150, 60);
        let started = info.shown().unwrap().times.started;
        assert_eq!(started, Some(at(90).as_second()));
    }
}
