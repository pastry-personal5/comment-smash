//! The matches of a day: their order, their status and which one is selected first.
//!
//! Times are seconds since 1970.

use super::clubs::Side;

const HOUR: i64 = 3600;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Match {
    /// The source's own ID.
    pub id: String,
    pub competition: Competition,
    pub home: Side,
    pub away: Side,
    pub kickoff: i64,
    /// What the source last said. The clock moves on after that.
    pub state: MatchState,
    /// The time zone of the stadium, if it is known.
    pub zone: Option<&'static str>,
}

/// In the order of the match list.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Competition {
    PremierLeague,
    FaCup,
    LeagueCup,
    ChampionsLeague,
    EuropaLeague,
    ConferenceLeague,
    Other,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MatchState {
    Scheduled,
    /// On that day, but the kickoff time is not known yet.
    TimeUnknown,
    Playing,
    Finished,
    Postponed,
    Cancelled,
    Abandoned,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MatchStatus {
    /// Seconds until kickoff.
    In(i64),
    TimeUnknown,
    Playing,
    Finished,
    Postponed,
    Cancelled,
    Abandoned,
}

impl MatchStatus {
    pub fn is_over(self) -> bool {
        matches!(
            self,
            Self::Finished | Self::Postponed | Self::Cancelled | Self::Abandoned
        )
    }
}

impl Match {
    pub fn status(&self, now: i64) -> MatchStatus {
        // Cup and European matches can have extra time and penalties.
        let lasts = match self.competition {
            Competition::PremierLeague => 2 * HOUR,
            _ => 3 * HOUR,
        };
        let ended = now >= self.kickoff + lasts;
        match self.state {
            MatchState::Finished => MatchStatus::Finished,
            MatchState::Postponed => MatchStatus::Postponed,
            MatchState::Cancelled => MatchStatus::Cancelled,
            MatchState::Abandoned => MatchStatus::Abandoned,
            MatchState::TimeUnknown => MatchStatus::TimeUnknown,
            MatchState::Scheduled | MatchState::Playing if ended => MatchStatus::Finished,
            MatchState::Scheduled if now < self.kickoff => MatchStatus::In(self.kickoff - now),
            MatchState::Scheduled | MatchState::Playing => MatchStatus::Playing,
        }
    }

    pub fn is_between(&self, one: &Side, other: &Side) -> bool {
        (&self.home, &self.away) == (one, other) || (&self.home, &self.away) == (other, one)
    }
}

/// Puts matches in the order of the list: by competition, then the earliest kickoff first.
pub fn sort(matches: &mut [Match]) {
    matches.sort_by(|a, b| {
        let key = |m: &Match| (m.competition, m.kickoff);
        key(a)
            .cmp(&key(b))
            .then_with(|| a.home.name().cmp(b.home.name()))
    });
}

/// The match to select before the viewer chooses: the one between the clubs used last, or else
/// the only one that is playing now or starts within an hour.
pub fn suggested<'a>(
    matches: &'a [Match],
    last: Option<&(Side, Side)>,
    now: i64,
) -> Option<&'a Match> {
    let again = last.and_then(|(home, away)| matches.iter().find(|m| m.is_between(home, away)));
    if again.is_some() {
        return again;
    }
    let mut near = matches.iter().filter(|m| match m.status(now) {
        MatchStatus::Playing => true,
        MatchStatus::In(seconds) => seconds <= HOUR,
        _ => false,
    });
    near.next().filter(|_| near.next().is_none())
}

#[cfg(test)]
pub mod tests {
    use super::super::clubs::by_id;
    use super::*;

    pub fn game(id: &str, competition: Competition, clubs: [&str; 2], kickoff: i64) -> Match {
        let [home, away] =
            clubs.map(|id| by_id(id).map_or_else(|| Side::Other(id.into()), Side::Club));
        Match {
            id: id.into(),
            competition,
            home,
            away,
            kickoff,
            state: MatchState::Scheduled,
            zone: None,
        }
    }

    #[test]
    fn matches_are_grouped_by_competition_and_then_by_kickoff() {
        use Competition::*;
        let mut matches = [
            game("a", Other, ["arsenal", "x"], 1),
            game("b", ChampionsLeague, ["y", "liverpool"], 1),
            game("c", PremierLeague, ["everton", "fulham"], 9),
            game("d", PremierLeague, ["leeds-united", "chelsea"], 5),
            game("e", FaCup, ["brighton", "z"], 1),
            game("f", PremierLeague, ["arsenal", "ipswich-town"], 9),
        ];
        sort(&mut matches);
        let order: String = matches.iter().map(|m| m.id.as_str()).collect();
        assert_eq!(order, "dfceba");
    }

    #[test]
    fn the_status_follows_the_clock_unless_the_source_knows_better() {
        let league = game("a", Competition::PremierLeague, ["arsenal", "everton"], 0);
        assert_eq!(league.status(-1500), MatchStatus::In(1500));
        assert_eq!(league.status(0), MatchStatus::Playing);
        assert_eq!(league.status(2 * HOUR - 1), MatchStatus::Playing);
        assert_eq!(league.status(2 * HOUR), MatchStatus::Finished);
        let cup = game("b", Competition::FaCup, ["arsenal", "x"], 0);
        assert_eq!(cup.status(3 * HOUR - 1), MatchStatus::Playing);
        assert_eq!(cup.status(3 * HOUR), MatchStatus::Finished);
        let known = |state| Match {
            state,
            ..league.clone()
        };
        assert_eq!(
            known(MatchState::Finished).status(60),
            MatchStatus::Finished
        );
        assert_eq!(
            known(MatchState::Postponed).status(-60),
            MatchStatus::Postponed
        );
        // It started early.
        assert_eq!(known(MatchState::Playing).status(-60), MatchStatus::Playing);
        assert_eq!(
            known(MatchState::Playing).status(3 * HOUR),
            MatchStatus::Finished
        );
        assert!(!known(MatchState::TimeUnknown).status(9 * HOUR).is_over());
    }

    #[test]
    fn only_a_single_near_match_is_suggested() {
        use Competition::PremierLeague;
        let playing = game("a", PremierLeague, ["arsenal", "everton"], 0);
        let soon = game("b", PremierLeague, ["chelsea", "fulham"], HOUR + 60);
        let later = game("c", PremierLeague, ["brighton", "liverpool"], 9 * HOUR);
        let all = [playing, soon, later];
        fn id<'a>(all: &'a [Match], last: Option<&(Side, Side)>, now: i64) -> Option<&'a str> {
            suggested(all, last, now).map(|m| m.id.as_str())
        }
        assert_eq!(id(&all, None, 30), Some("a"));
        assert_eq!(id(&all, None, 60), None);
        assert_eq!(id(&all[2..], None, 60), None);
        let sides = |one, other| {
            let m = game("", PremierLeague, [one, other], 0);
            (m.home, m.away)
        };
        // The clubs used last come first, in either order.
        assert_eq!(
            id(&all, Some(&sides("liverpool", "brighton")), 30),
            Some("c")
        );
        assert_eq!(
            id(&all, Some(&sides("liverpool", "arsenal")), 30),
            Some("a")
        );
    }
}
