//! What Info shows about one match, which request comes next, and what the viewer may see yet.
//!
//! Pairs hold the home side first. Wall-clock times are seconds since 1970.

use std::collections::VecDeque;
use std::time::Duration;

use super::matches::{Competition, MatchState};

const MINUTE: i64 = 60;
const HOUR: i64 = 60 * MINUTE;
const STATE_EVERY: i64 = 90;
const STATE_EVERY_AT_HALF_TIME: i64 = 3 * MINUTE;
const LINEUPS_FROM: i64 = 40 * MINUTE;
const LINEUPS_EVERY: i64 = 15 * MINUTE;
const LINEUPS_UNTIL: i64 = 20 * MINUTE;
/// Requests a whole match needs once the table and form are in.
const FOR_A_MATCH: u32 = 81;
/// Requests for the table and form.
const BACKGROUND: u32 = 4;
/// A match that has not finished by then has been given up by the source.
const GIVE_UP: i64 = 6 * HOUR;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    NotStarted,
    FirstHalf,
    HalfTime,
    SecondHalf,
    ExtraTime,
    /// A pause in extra time.
    BreakTime,
    Penalties,
    /// Playing, but the source does not say which half.
    Playing,
    Interrupted,
    Finished,
    AfterExtraTime,
    AfterPenalties,
    Awarded,
    Postponed,
    Cancelled,
    Abandoned,
    Unknown,
}

impl Phase {
    pub fn is_over(self) -> bool {
        self.is_finished()
            || matches!(
                self,
                Self::Awarded | Self::Postponed | Self::Cancelled | Self::Abandoned
            )
    }

    fn is_finished(self) -> bool {
        matches!(
            self,
            Self::Finished | Self::AfterExtraTime | Self::AfterPenalties
        )
    }

    pub fn is_playing(self) -> bool {
        !self.is_over() && !matches!(self, Self::NotStarted | Self::Unknown)
    }

    /// The same in the coarser words of the match list.
    pub fn for_list(self) -> MatchState {
        match self {
            Self::NotStarted | Self::Unknown => MatchState::Scheduled,
            Self::Postponed => MatchState::Postponed,
            Self::Cancelled => MatchState::Cancelled,
            Self::Abandoned => MatchState::Abandoned,
            _ if self.is_over() => MatchState::Finished,
            _ => MatchState::Playing,
        }
    }
}

/// The match as one reply gave it. The next one can have a lower score or fewer events.
#[derive(Debug, Clone, PartialEq)]
pub struct Observation {
    pub phase: Phase,
    /// It stays at 45 or 90 in added time.
    pub minute: Option<u32>,
    pub score: Option<[u32; 2]>,
    pub penalties: Option<[u32; 2]>,
    /// In the order of the source, oldest first.
    pub events: Vec<Event>,
    pub statistics: Vec<(Statistic, [Option<f64>; 2])>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Event {
    /// Such as “90+1”.
    pub minute: String,
    /// 0 for the home side, 1 for the away side.
    pub side: usize,
    pub kind: EventKind,
    /// The one who came off, in a substitution.
    pub player: Option<String>,
    /// Who gave the assist, or came on.
    pub other: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EventKind {
    Goal,
    OwnGoal,
    PenaltyGoal,
    MissedPenalty,
    YellowCard,
    RedCard,
    Substitution,
    GoalConfirmed,
    GoalCancelled,
    GoalCancelledOffside,
    PenaltyGiven,
    PenaltyCancelled,
}

/// In the order they are shown.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Statistic {
    /// From 0 to 1.
    Possession,
    ExpectedGoals,
    Shots,
    ShotsOnTarget,
    BigChances,
    Corners,
    Offsides,
    Fouls,
    YellowCards,
    RedCards,
    Passes,
    Saves,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MatchDetails {
    pub competition: Competition,
    pub round: Option<String>,
    pub venue: Option<String>,
    pub referee: Option<String>,
    pub weather: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Lineup {
    pub formation: Option<String>,
    /// From the goalkeeper to the forwards.
    pub rows: Vec<Vec<String>>,
    pub substitutes: Vec<String>,
}

impl Lineup {
    /// Whether it names 11 different starters.
    fn is_complete(&self) -> bool {
        let mut starters: Vec<_> = self.rows.iter().flatten().collect();
        starters.sort_unstable();
        starters.dedup();
        starters.len() == 11 && self.rows.iter().flatten().count() == 11
    }

    /// Whether the rows are the ones that the formation names, after the goalkeeper.
    pub fn fits_formation(&self) -> bool {
        let Some(formation) = &self.formation else {
            return false;
        };
        let lines = formation.split('-').map(|line| line.parse().ok());
        let rows = self.rows.iter().map(|row| Some(row.len()));
        std::iter::once(Some(1)).chain(lines).eq(rows)
    }
}

pub fn are_usable(lineups: &[Lineup; 2]) -> bool {
    lineups.iter().all(Lineup::is_complete)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TableRow {
    pub position: u32,
    pub club: String,
    pub is_in_match: bool,
    pub played: u32,
    pub goal_difference: i32,
    pub points: i32,
}

/// A finished game.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Game {
    pub kickoff: i64,
    pub home: String,
    pub away: String,
    pub score: [u32; 2],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GameResult {
    Won,
    Drawn,
    Lost,
}

/// What a request asks for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Item {
    State,
    Lineups,
    Table,
    LastFive(usize),
    Meetings,
}

pub const BACKGROUND_ITEMS: [Item; BACKGROUND as usize] = [
    Item::Table,
    Item::LastFive(0),
    Item::LastFive(1),
    Item::Meetings,
];

/// Where the requests for a match stand.
#[derive(Debug, Clone)]
pub struct Progress {
    pub kickoff: i64,
    /// Cup and European matches can take longer.
    pub can_have_extra_time: bool,
    pub phase: Option<Phase>,
    /// When the match state was last asked for.
    pub state_asked: Option<i64>,
    pub lineups_asked: Option<i64>,
    pub has_lineups: bool,
    /// How many of [`BACKGROUND_ITEMS`] were asked for.
    pub background_asked: usize,
    pub requests_left: Option<u32>,
}

impl Progress {
    fn is_over(&self) -> bool {
        self.phase.is_some_and(Phase::is_over)
    }

    /// Seconds the match can still take. It is never short, because the end is a guess.
    fn remaining(&self, now: i64) -> i64 {
        let lasts = if self.can_have_extra_time { 3 } else { 2 };
        (self.kickoff + lasts * HOUR - now).max(15 * MINUTE)
    }

    /// Whether the table and form would take requests that the match itself needs.
    pub fn skips_background(&self, now: i64) -> bool {
        let Some(left) = self.requests_left else {
            return false;
        };
        let waiting = (BACKGROUND_ITEMS.len() - self.background_asked) as u32;
        let needed = if self.is_over() {
            0
        } else if now < self.kickoff {
            FOR_A_MATCH
        } else {
            (self.remaining(now) / STATE_EVERY) as u32
        };
        left < needed + waiting
    }

    /// The request to send now, if any.
    pub fn due(&self, now: i64) -> Option<Item> {
        // The first reply also holds the match details, and says how many requests are left.
        if self.state_asked.is_none() {
            return Some(Item::State);
        }
        if self.is_over() {
            let was_played = self.phase.is_some_and(Phase::is_finished);
            if was_played && !self.has_lineups && self.lineups_asked.is_none() {
                return Some(Item::Lineups);
            }
        } else {
            if self.state_due(now) {
                return Some(Item::State);
            }
            if self.lineups_due(now) {
                return Some(Item::Lineups);
            }
        }
        // Until a reply gives the requests left, keep them for the match.
        self.requests_left?;
        if self.skips_background(now) {
            return None;
        }
        BACKGROUND_ITEMS.get(self.background_asked).copied()
    }

    fn state_due(&self, now: i64) -> bool {
        if now < self.kickoff || now > self.kickoff + GIVE_UP {
            return false;
        }
        let usual = match self.phase {
            Some(Phase::HalfTime) => STATE_EVERY_AT_HALF_TIME,
            _ => STATE_EVERY,
        };
        // Spreads the last requests until the expected end, keeping two for the lineups.
        let spread = self.requests_left.map_or(0, |left| {
            self.remaining(now) / i64::from(left.saturating_sub(2).max(1))
        });
        let last = self.state_asked.filter(|asked| *asked >= self.kickoff);
        last.is_none_or(|asked| now - asked >= usual.max(spread))
    }

    fn lineups_due(&self, now: i64) -> bool {
        !self.has_lineups
            && now >= self.kickoff - LINEUPS_FROM
            && match self.lineups_asked {
                None => true,
                Some(asked) => now - asked >= LINEUPS_EVERY && now <= self.kickoff + LINEUPS_UNTIL,
            }
    }
}

/// Values that are held back until they are old enough to show.
///
/// What was shown is never taken back, whatever the delay changes to. Only a newer value
/// replaces it.
#[derive(Debug)]
pub struct Delayed<T> {
    waiting: VecDeque<(Duration, T)>,
    shown: Option<T>,
}

impl<T> Default for Delayed<T> {
    fn default() -> Self {
        Self {
            waiting: VecDeque::new(),
            shown: None,
        }
    }
}

impl<T> Delayed<T> {
    /// `at` is when the value was received, on a clock that never goes back.
    pub fn push(&mut self, at: Duration, value: T) {
        self.waiting.push_back((at, value));
    }

    /// Shows the newest value that is at least `delay` old.
    pub fn advance(&mut self, now: Duration, delay: Duration) {
        while let Some((at, _)) = self.waiting.front()
            && now.saturating_sub(*at) >= delay
        {
            self.shown = self.waiting.pop_front().map(|(_, value)| value);
        }
    }

    pub fn shown(&self) -> Option<&T> {
        self.shown.as_ref()
    }

    pub fn is_waiting(&self) -> bool {
        !self.waiting.is_empty()
    }
}

/// When the match started and ended, as far as the app saw the change happen.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Times {
    pub started: Option<i64>,
    pub ended: Option<i64>,
}

impl Times {
    /// `at` is when `now` was received, and `before` is the observation before it.
    pub fn observe(&mut self, before: Option<Phase>, now: Phase, at: i64) {
        if before == Some(Phase::NotStarted) && now.is_playing() {
            self.started = Some(at);
        }
        if before.is_some_and(Phase::is_playing) && now.is_finished() {
            self.ended = Some(at);
        } else if !now.is_finished() {
            self.ended = None;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const KICKOFF: i64 = 1_000_000;

    /// A match with its first reply in and nothing else to ask for.
    fn progress() -> Progress {
        Progress {
            kickoff: KICKOFF,
            can_have_extra_time: false,
            phase: Some(Phase::NotStarted),
            state_asked: Some(KICKOFF - 3 * HOUR),
            lineups_asked: None,
            has_lineups: false,
            background_asked: BACKGROUND_ITEMS.len(),
            requests_left: Some(100),
        }
    }

    /// Plays a whole match and counts the requests of each kind.
    fn follow(mut progress: Progress, from: i64, until: i64) -> (u32, u32, u32) {
        let (mut states, mut lineups, mut background) = (0, 0, 0);
        for now in from..KICKOFF + 5 * HOUR {
            let Some(item) = progress.due(now) else {
                continue;
            };
            let left = progress.requests_left.unwrap();
            assert!(left > 0, "no requests are left at {}", now - KICKOFF);
            progress.requests_left = Some(left - 1);
            match item {
                Item::State => {
                    states += 1;
                    progress.state_asked = Some(now);
                    progress.phase = Some(match now - KICKOFF {
                        ..0 => Phase::NotStarted,
                        _ if now >= until => Phase::Finished,
                        2700..3600 => Phase::HalfTime,
                        _ => Phase::SecondHalf,
                    });
                }
                Item::Lineups => {
                    lineups += 1;
                    progress.lineups_asked = Some(now);
                }
                _ => {
                    // After the match, nothing else needs the requests.
                    background += u32::from(!progress.is_over());
                    progress.background_asked += 1;
                }
            }
        }
        (states, lineups, background)
    }

    #[test]
    fn nothing_is_asked_long_before_kickoff() {
        let mut progress = progress();
        assert_eq!(progress.due(KICKOFF - 2 * HOUR), None);
        progress.state_asked = None;
        assert_eq!(progress.due(KICKOFF - 2 * HOUR), Some(Item::State));
    }

    #[test]
    fn lineups_are_asked_for_until_they_are_there_or_too_late() {
        let mut progress = progress();
        let from = KICKOFF - LINEUPS_FROM;
        assert_eq!(progress.due(from - 1), None);
        assert_eq!(progress.due(from), Some(Item::Lineups));
        progress.lineups_asked = Some(from);
        assert_eq!(progress.due(from + LINEUPS_EVERY - 1), None);
        assert_eq!(progress.due(from + LINEUPS_EVERY), Some(Item::Lineups));
        progress.has_lineups = true;
        assert_eq!(progress.due(from + LINEUPS_EVERY), None);
        progress.has_lineups = false;
        progress.state_asked = Some(KICKOFF + LINEUPS_UNTIL);
        assert_eq!(progress.due(KICKOFF + LINEUPS_UNTIL + 1), None);
        // Someone who opens the app late still gets them.
        progress.lineups_asked = None;
        assert_eq!(
            progress.due(KICKOFF + LINEUPS_UNTIL + 1),
            Some(Item::Lineups)
        );
    }

    #[test]
    fn the_match_is_followed_from_kickoff_and_more_slowly_at_half_time() {
        let mut progress = progress();
        progress.has_lineups = true;
        assert_eq!(progress.due(KICKOFF - 1), None);
        assert_eq!(progress.due(KICKOFF), Some(Item::State));
        progress.state_asked = Some(KICKOFF);
        progress.phase = Some(Phase::FirstHalf);
        assert_eq!(progress.due(KICKOFF + 89), None);
        assert_eq!(progress.due(KICKOFF + 90), Some(Item::State));
        progress.phase = Some(Phase::HalfTime);
        assert_eq!(progress.due(KICKOFF + 179), None);
        assert_eq!(progress.due(KICKOFF + 180), Some(Item::State));
    }

    #[test]
    fn a_whole_match_fits_the_daily_limit() {
        let first = Progress {
            state_asked: None,
            background_asked: 0,
            requests_left: Some(98),
            ..progress()
        };
        let full_time = KICKOFF + 115 * MINUTE;
        let (states, lineups, background) = follow(first, KICKOFF - HOUR, full_time);
        assert!((68..76).contains(&states), "{states}");
        assert_eq!((lineups, background), (5, 4));
    }

    #[test]
    fn few_requests_are_spread_until_the_end() {
        for left in [10, 30, 60] {
            let few = Progress {
                background_asked: 0,
                requests_left: Some(left),
                ..progress()
            };
            let (states, _, background) = follow(few, KICKOFF - HOUR, KICKOFF + 115 * MINUTE);
            assert_eq!(background, 0);
            assert!(states >= left / 2, "{states} of {left}");
        }
        // Extra time and penalties, in a cup match.
        let cup = Progress {
            can_have_extra_time: true,
            requests_left: Some(90),
            ..progress()
        };
        follow(cup, KICKOFF - HOUR, KICKOFF + 170 * MINUTE);
    }

    #[test]
    fn requests_stop_after_the_match() {
        for phase in [Phase::Postponed, Phase::Cancelled, Phase::Awarded] {
            let mut progress = progress();
            progress.phase = Some(phase);
            assert_eq!(progress.due(KICKOFF + HOUR), None);
        }
        let mut progress = progress();
        progress.phase = Some(Phase::Finished);
        progress.background_asked = 3;
        // One more look for what was never asked for, such as for a recording.
        assert_eq!(progress.due(KICKOFF + 9 * HOUR), Some(Item::Lineups));
        progress.lineups_asked = Some(KICKOFF + 9 * HOUR);
        assert_eq!(progress.due(KICKOFF + 9 * HOUR), Some(Item::Meetings));
        progress.background_asked = 4;
        assert_eq!(progress.due(KICKOFF + 9 * HOUR), None);
        // A match that the source never finishes.
        progress.phase = Some(Phase::SecondHalf);
        assert_eq!(progress.due(KICKOFF + 7 * HOUR), None);
    }

    #[test]
    fn values_are_shown_once_they_are_old_enough() {
        let second = Duration::from_secs;
        let mut score = Delayed::default();
        score.push(second(10), "0-0");
        score.push(second(100), "1-0");
        score.advance(second(69), second(60));
        assert_eq!(score.shown(), None);
        score.advance(second(70), second(60));
        assert_eq!(score.shown(), Some(&"0-0"));
        score.advance(second(130), second(30));
        assert_eq!(score.shown(), Some(&"1-0"));
        // A longer delay does not take the goal back.
        score.advance(second(131), second(120));
        assert_eq!(score.shown(), Some(&"1-0"));
        // A cancelled goal does, once it is old enough itself.
        score.push(second(140), "0-0");
        score.advance(second(259), second(120));
        assert_eq!(score.shown(), Some(&"1-0"));
        assert!(score.is_waiting());
        score.advance(second(260), second(120));
        assert_eq!(score.shown(), Some(&"0-0"));
    }

    #[test]
    fn only_changes_that_were_seen_give_a_time() {
        let mut times = Times::default();
        times.observe(None, Phase::SecondHalf, 5);
        assert_eq!(times, Times::default());
        times.observe(Some(Phase::NotStarted), Phase::FirstHalf, 6);
        times.observe(Some(Phase::FirstHalf), Phase::HalfTime, 7);
        times.observe(Some(Phase::HalfTime), Phase::Finished, 8);
        times.observe(Some(Phase::Finished), Phase::Finished, 9);
        assert_eq!((times.started, times.ended), (Some(6), Some(8)));
        // The source corrects itself.
        times.observe(Some(Phase::Finished), Phase::SecondHalf, 10);
        assert_eq!(times.ended, None);
        let mut late = Times::default();
        late.observe(None, Phase::Finished, 8);
        assert_eq!(late, Times::default());
    }

    #[test]
    fn a_lineup_needs_eleven_different_starters() {
        let names = |count: usize| (0..count).map(|n| n.to_string()).collect::<Vec<_>>();
        let lineup = |rows: &[usize]| {
            let mut all = names(rows.iter().sum()).into_iter();
            Lineup {
                formation: Some("4-4-2".into()),
                rows: rows
                    .iter()
                    .map(|n| all.by_ref().take(*n).collect())
                    .collect(),
                substitutes: Vec::new(),
            }
        };
        let good = lineup(&[1, 4, 4, 2]);
        assert!(good.fits_formation());
        assert!(are_usable(&[good.clone(), good.clone()]));
        assert!(!lineup(&[1, 4, 3, 3]).fits_formation());
        assert!(!are_usable(&[good.clone(), lineup(&[1, 4, 4])]));
        let mut twice = good.clone();
        twice.rows[1][0] = twice.rows[0][0].clone();
        assert!(!are_usable(&[good, twice]));
    }
}
