//! Reads matches from Highlightly. Only this file knows its addresses, JSON and IDs.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, PoisonError, RwLock};
use std::time::Instant;

use jiff::Timestamp;
use jiff::civil::Date;
use reqwest::StatusCode;
use reqwest::header::{HeaderMap, HeaderValue};
use serde::Deserialize;
use serde::de::DeserializeOwned;
use serde_json::Value;

use super::web::{Reply, Web, header_number, plain};
use crate::app::connection::Key;
use crate::app::match_info::{InfoSource, Reply as Info};
use crate::app::match_list::{MatchSource, Region};
use crate::app::session::Pending;
use crate::app::status::Reporter;
use crate::domain::clubs::{Club, Side, by_id};
use crate::domain::match_info::{
    Event, EventKind, Game as PastGame, GameResult, Item, Lineup, MatchDetails, Observation, Phase,
    Statistic, TableRow,
};
use crate::domain::matches::{Competition, Match, MatchState};
use crate::domain::status::Problem;
use crate::domain::web::{Quota, WebFailure, WebSource};

const ENDPOINT: &str = "https://soccer.highlightly.net";
/// Far more matches than one day has.
const MOST_PAGES: usize = 5;
/// More than any match has, so a broken reply cannot fill the panel.
const MOST_EVENTS: usize = 100;
const MOST_ROWS: usize = 40;
const MOST_PLAYERS: usize = 30;

/// Highlightly's team ID and our own.
const TEAMS: [(u64, &str); 20] = [
    (36526, "arsenal"),
    (56950, "aston-villa"),
    (30569, "bournemouth"),
    (47589, "brentford"),
    (44185, "brighton"),
    (42483, "chelsea"),
    (1146230, "coventry-city"),
    (45036, "crystal-palace"),
    (39079, "everton"),
    (31420, "fulham"),
    (55248, "hull-city"),
    (49291, "ipswich-town"),
    (54397, "leeds-united"),
    (34824, "liverpool"),
    (43334, "manchester-city"),
    (28867, "manchester-united"),
    (29718, "newcastle-united"),
    (56099, "nottingham-forest"),
    (635630, "sunderland"),
    (40781, "tottenham-hotspur"),
];

/// Where the other clubs of the 2026/27 European competitions play at home, by team ID. Update
/// it each season. Shakhtar Donetsk and Hapoel Beer Sheva are left out, because they play their
/// home matches in other countries.
#[rustfmt::skip]
const HOME_ZONES: [(&str, &[u64]); 34] = [
    ("Europe/London", &[210981, 216938]),
    ("Europe/Madrid", &[461175, 450963, 462877, 454367, 451814, 467132, 458622, 465430]),
    ("Europe/Paris", &[73119, 68013, 99500, 80778, 68864, 69715]),
    ("Europe/Monaco", &[78225]),
    ("Europe/Rome", &[762429, 430539, 419476, 423731, 422880, 416923, 425433]),
    ("Europe/Berlin", &[141199, 134391, 147156, 148007, 143752, 142901, 136944]),
    ("Europe/Lisbon", &[194812, 181196, 180345, 4084733, 185451]),
    ("Europe/Istanbul", &[549679, 520745, 467983, 850082]),
    ("Europe/Brussels", &[485003, 1186227, 472238, 626269, 537765]),
    ("Europe/Amsterdam", &[168431, 178643, 352247, 171835, 353949, 165878]),
    ("Europe/Vienna", &[873910, 486705, 542871]),
    ("Europe/Oslo", &[646693, 279061, 273955, 272253]),
    ("Europe/Prague", &[477344, 483301, 535212, 955606]),
    ("Europe/Athens", &[490109, 471387, 957308, 525851]),
    ("Asia/Baku", &[11894360]),
    ("Europe/Bratislava", &[559040]),
    ("Europe/Budapest", &[554785]),
    ("Europe/Sofia", &[550530, 726687]),
    ("Europe/Zagreb", &[528404, 518192]),
    ("Europe/Ljubljana", &[3711144]),
    ("Asia/Nicosia", &[2895886, 2896737]),
    ("Europe/Warsaw", &[286720, 296081]),
    ("Asia/Yerevan", &[3135017]),
    ("Europe/Zurich", &[516490, 861996]),
    ("Europe/Copenhagen", &[339482, 341184, 346290, 338631]),
    ("Europe/Belgrade", &[509682]),
    ("Europe/Bucharest", &[538616]),
    ("Europe/Tirane", &[2832061]),
    ("Europe/Stockholm", &[1907024]),
    ("Europe/Riga", &[8616308]),
    ("Asia/Almaty", &[565848]),
    ("Asia/Tbilisi", &[2980986]),
    ("Europe/Vilnius", &[3295856]),
    ("Europe/Helsinki", &[992199]),
];

#[derive(Deserialize)]
struct Page {
    /// Read one by one, so that an odd match does not hide the others.
    data: Vec<Value>,
    pagination: Pagination,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Pagination {
    total_count: usize,
}

/// A match without its score, which must not go any further than the reply.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Game {
    id: u64,
    date: Timestamp,
    #[serde(default)]
    round: String,
    state: GameState,
    home_team: Team,
    away_team: Team,
    league: League,
}

#[derive(Deserialize)]
struct GameState {
    description: String,
}

#[derive(Deserialize)]
struct Team {
    id: u64,
    name: String,
}

#[derive(Deserialize)]
struct League {
    id: u64,
    season: Option<u32>,
}

/// What other requests need to know about a match, besides its ID.
#[derive(Debug, Clone, Copy)]
struct Ids {
    game: u64,
    teams: [u64; 2],
    league: u64,
    season: Option<u32>,
}

impl Ids {
    fn side(&self, team: u64) -> Option<usize> {
        self.teams.iter().position(|id| *id == team)
    }
}

impl Team {
    fn club(&self) -> Option<&'static Club> {
        let (_, id) = TEAMS.iter().find(|(team, _)| *team == self.id)?;
        by_id(id)
    }

    fn side(&self) -> Side {
        self.club()
            .map_or_else(|| Side::Other(plain(&self.name)), Side::Club)
    }

    fn home_zone(&self) -> Option<&'static str> {
        if self.club().is_some() {
            return Some("Europe/London");
        }
        let zones = HOME_ZONES.iter();
        zones
            .copied()
            .find_map(|(zone, teams)| teams.contains(&self.id).then_some(zone))
    }
}

impl Game {
    /// `None` without a Premier League club. Names are not enough to tell, because youth and
    /// women's teams share them.
    fn into_match(self, region: Region) -> Option<Match> {
        self.home_team.club().or(self.away_team.club())?;
        let zone = match region {
            Region::England => Some("Europe/London"),
            // A final is at a stadium that belongs to neither club.
            Region::World if self.round.trim().eq_ignore_ascii_case("final") => None,
            Region::World => self.home_team.home_zone(),
        };
        Some(Match {
            id: self.id.to_string(),
            competition: competition(self.league.id),
            home: self.home_team.side(),
            away: self.away_team.side(),
            kickoff: self.date.as_second(),
            state: state(&self.state.description),
            zone,
        })
    }
}

fn competition(league: u64) -> Competition {
    match league {
        33973 => Competition::PremierLeague,
        39079 => Competition::FaCup,
        41632 => Competition::LeagueCup,
        2486 => Competition::ChampionsLeague,
        3337 => Competition::EuropaLeague,
        722432 => Competition::ConferenceLeague,
        _ => Competition::Other,
    }
}

fn state(description: &str) -> MatchState {
    match description {
        "To be announced" => MatchState::TimeUnknown,
        _ => phase(description).for_list(),
    }
}

fn phase(description: &str) -> Phase {
    match description {
        "Not started" | "To be announced" => Phase::NotStarted,
        "First half" => Phase::FirstHalf,
        "Half time" => Phase::HalfTime,
        "Second half" => Phase::SecondHalf,
        "Extra time" => Phase::ExtraTime,
        "Break time" => Phase::BreakTime,
        "Penalties" => Phase::Penalties,
        "In progress" => Phase::Playing,
        "Suspended" | "Interrupted" => Phase::Interrupted,
        "Finished" => Phase::Finished,
        "Finished after extra time" => Phase::AfterExtraTime,
        "Finished after penalties" => Phase::AfterPenalties,
        "Awarded" => Phase::Awarded,
        "Postponed" => Phase::Postponed,
        "Cancelled" => Phase::Cancelled,
        "Abandoned" => Phase::Abandoned,
        _ => {
            tracing::warn!("unknown match state");
            Phase::Unknown
        }
    }
}

/// Every clone uses the same key.
#[derive(Clone)]
pub struct Highlightly {
    web: Web,
    endpoint: String,
    key: Arc<RwLock<Option<HeaderValue>>>,
    /// The matches this source gave out in this run, by their ID.
    known: Arc<Mutex<HashMap<u64, Ids>>>,
    quota: Arc<Mutex<Option<Quota>>>,
    status: Reporter,
}

impl Highlightly {
    pub fn new(web: Web, status: Reporter) -> Self {
        Self {
            web,
            endpoint: ENDPOINT.into(),
            key: Arc::default(),
            known: Arc::default(),
            quota: Arc::default(),
            status,
        }
    }

    async fn list(&self, date: Date, region: Region) -> Result<Vec<Match>, WebFailure> {
        let date = date.to_string();
        let country = match region {
            Region::England => "England",
            Region::World => "World",
        };
        let mut matches = Vec::new();
        let mut read = 0;
        for _ in 0..MOST_PAGES {
            let offset = read.to_string();
            let query = [
                ("countryName", country),
                ("date", &date),
                ("timezone", "Europe/London"),
                ("offset", &offset),
            ];
            let page: Page = self.get("matches", "/matches", &query).await?;
            read += page.data.len();
            let is_last = page.data.is_empty() || read >= page.pagination.total_count;
            matches.extend(self.matches_in(page, region));
            if is_last {
                break;
            }
        }
        Ok(matches)
    }

    fn matches_in(&self, page: Page, region: Region) -> Vec<Match> {
        let mut known = self.known.lock().unwrap_or_else(PoisonError::into_inner);
        let games = page.data.into_iter().filter_map(|game| {
            let game = serde_json::from_value::<Game>(game).ok();
            if game.is_none() {
                tracing::warn!("unreadable match left out");
            }
            let game = game?;
            let ids = Ids {
                game: game.id,
                teams: [game.home_team.id, game.away_team.id],
                league: game.league.id,
                season: game.league.season,
            };
            let game = game.into_match(region)?;
            known.insert(ids.game, ids);
            Some(game)
        });
        games.collect()
    }

    async fn search(
        &self,
        club: &'static Club,
        is_home: bool,
        date: Date,
    ) -> Result<Vec<Match>, WebFailure> {
        let team = TEAMS.iter().find(|(_, id)| *id == club.id);
        let (team, _) = team.ok_or(WebFailure::Unusable)?;
        let (team, date) = (team.to_string(), date.to_string());
        let side = if is_home { "homeTeamId" } else { "awayTeamId" };
        let query = [
            (side, team.as_str()),
            ("date", &date),
            ("timezone", "Europe/London"),
        ];
        let page: Page = self.get("find", "/matches", &query).await?;
        // The stadium zone is not needed here, so the region does not matter.
        Ok(self.matches_in(page, Region::World))
    }

    async fn info(&self, id: &str, item: Item) -> Result<Info, WebFailure> {
        let ids = {
            let known = self.known.lock().unwrap_or_else(PoisonError::into_inner);
            let id = id.parse().ok();
            id.and_then(|id: u64| known.get(&id).copied())
        };
        let ids = ids.ok_or(WebFailure::Unusable)?;
        let [home, away] = ids.teams.map(|team| team.to_string());
        match item {
            Item::State => {
                let path = format!("/matches/{}", ids.game);
                let reply: [FullGame; 1] = self.get("state", &path, &[]).await?;
                let [game] = reply;
                Ok(game.into_info(&ids))
            }
            Item::Lineups => {
                let path = format!("/lineups/{}", ids.game);
                let reply: Lineups = self.get("lineups", &path, &[]).await?;
                Ok(Info::Lineups(reply.into_lineups()))
            }
            Item::Table => {
                let (league, season) = (ids.league.to_string(), ids.season.unwrap_or_default());
                let query = [
                    ("leagueId", league.as_str()),
                    ("season", &season.to_string()),
                ];
                let reply: Standings = self.get("table", "/standings", &query).await?;
                Ok(Info::Table(reply.into_table(&ids)))
            }
            Item::LastFive(side) => {
                let team = [&home, &away][side];
                let query = [("teamId", team.as_str())];
                let games: Vec<Value> = self.get("last five", "/last-five-games", &query).await?;
                let team = ids.teams[side];
                let results = finished(games, &ids).into_iter().map(|game| {
                    let [ours, theirs] = match game.home_team.id == team {
                        true => game.score,
                        false => [game.score[1], game.score[0]],
                    };
                    match ours.cmp(&theirs) {
                        std::cmp::Ordering::Greater => GameResult::Won,
                        std::cmp::Ordering::Equal => GameResult::Drawn,
                        std::cmp::Ordering::Less => GameResult::Lost,
                    }
                });
                Ok(Info::LastFive(side, results.take(5).collect()))
            }
            Item::Meetings => {
                let query = [("teamIdOne", home.as_str()), ("teamIdTwo", away.as_str())];
                let games: Vec<Value> = self.get("meetings", "/head-2-head", &query).await?;
                let games = finished(games, &ids).into_iter().map(|game| PastGame {
                    kickoff: game.date.as_second(),
                    home: game.home_team.side().name().into(),
                    away: game.away_team.side().name().into(),
                    score: game.score,
                });
                Ok(Info::Meetings(games.take(10).collect()))
            }
        }
    }

    async fn get<T: DeserializeOwned>(
        &self,
        kind: &'static str,
        path: &str,
        query: &[(&str, &str)],
    ) -> Result<T, WebFailure> {
        let sent = Instant::now();
        let result = self.send(path, query).await;
        let left = result.as_ref().ok().and_then(|(_, quota)| *quota);
        let result = result.and_then(|(reply, _)| read(&reply));
        tracing::info!(
            source = "highlightly",
            kind,
            duration_ms = sent.elapsed().as_millis() as u64,
            requests_left = left.map(|quota| quota.limit - quota.used),
            result = result
                .as_ref()
                .err()
                .map_or("Ok".into(), |e| format!("{e:?}")),
            "match info request"
        );
        // Without a key nothing was sent, so nothing failed.
        if let Err(failure) = &result
            && *failure != WebFailure::NotConfigured
        {
            let problem = Problem::WebFailed(WebSource::Highlightly, *failure);
            self.status.problem(problem);
        }
        result
    }

    async fn send(
        &self,
        path: &str,
        query: &[(&str, &str)],
    ) -> Result<(Reply, Option<Quota>), WebFailure> {
        let key = {
            let key = self.key.read().unwrap_or_else(PoisonError::into_inner);
            key.clone().ok_or(WebFailure::NotConfigured)?
        };
        let headers = HeaderMap::from_iter([("x-rapidapi-key".parse().expect("a header"), key)]);
        let address = format!("{}{path}", self.endpoint);
        let reply = self.web.get(&address, query, headers).await?;
        let quota = quota(&reply.headers);
        if let Some(quota) = quota {
            self.status.quota(WebSource::Highlightly, quota);
            *self.quota.lock().unwrap_or_else(PoisonError::into_inner) = Some(quota);
        }
        Ok((reply, quota))
    }
}

fn quota(headers: &HeaderMap) -> Option<Quota> {
    let limit = header_number(headers, "x-ratelimit-requests-limit")?;
    let left = header_number(headers, "x-ratelimit-requests-remaining")?;
    Some(Quota {
        used: limit.saturating_sub(left),
        limit,
    })
}

fn read<T: DeserializeOwned>(reply: &Reply) -> Result<T, WebFailure> {
    match reply.status {
        StatusCode::OK => serde_json::from_slice(&reply.body).map_err(|_| WebFailure::Unusable),
        StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN => Err(WebFailure::KeyRefused),
        StatusCode::TOO_MANY_REQUESTS => Err(WebFailure::QuotaUsedUp),
        _ => Err(WebFailure::Unusable),
    }
}

impl InfoSource for Highlightly {
    fn find(
        &self,
        club: &'static Club,
        is_home: bool,
        date: Date,
    ) -> Pending<Result<Vec<Match>, WebFailure>> {
        let highlightly = self.clone();
        Box::pin(async move { highlightly.search(club, is_home, date).await })
    }

    fn read(&self, id: &str, item: Item) -> Pending<Result<Info, WebFailure>> {
        let (highlightly, id) = (self.clone(), id.to_owned());
        Box::pin(async move { highlightly.info(&id, item).await })
    }

    fn requests_left(&self) -> Option<u32> {
        let quota = *self.quota.lock().unwrap_or_else(PoisonError::into_inner);
        quota.map(|quota| quota.limit - quota.used)
    }
}

/// A match with everything Info shows. Missing parts are left out.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct FullGame {
    state: FullState,
    #[serde(default)]
    round: Option<String>,
    #[serde(default)]
    venue: Option<Venue>,
    #[serde(default)]
    referee: Option<Referee>,
    #[serde(default)]
    forecast: Option<Forecast>,
    #[serde(default)]
    events: Option<Vec<Value>>,
    #[serde(default)]
    statistics: Option<Vec<TeamStatistics>>,
}

#[derive(Deserialize)]
struct FullState {
    description: String,
    clock: Option<u32>,
    #[serde(default)]
    score: Option<Score>,
}

#[derive(Deserialize)]
struct Score {
    current: Option<String>,
    penalties: Option<String>,
}

#[derive(Deserialize)]
struct Venue {
    name: Option<String>,
    city: Option<String>,
}

#[derive(Deserialize)]
struct Referee {
    name: Option<String>,
}

#[derive(Deserialize)]
struct Forecast {
    status: Option<String>,
    temperature: Option<String>,
}

#[derive(Deserialize)]
struct RawEvent {
    team: TeamId,
    time: String,
    #[serde(rename = "type")]
    kind: String,
    player: Option<String>,
    assist: Option<String>,
    /// The one who came on, despite the name. `player` came off.
    substituted: Option<String>,
}

#[derive(Deserialize)]
struct TeamId {
    id: u64,
}

#[derive(Deserialize)]
struct TeamStatistics {
    team: TeamId,
    statistics: Vec<RawStatistic>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawStatistic {
    display_name: String,
    value: Value,
}

/// Reads “2 - 5”.
fn score(text: &str) -> Option<[u32; 2]> {
    let (home, away) = text.split_once('-')?;
    Some([home.trim().parse().ok()?, away.trim().parse().ok()?])
}

fn some_plain(text: Option<String>) -> Option<String> {
    text.map(|text| plain(&text))
        .filter(|text| !text.is_empty())
}

impl FullGame {
    fn into_info(self, ids: &Ids) -> Info {
        let mut unknown = 0;
        let events = self.events.unwrap_or_default().into_iter();
        let events = events.take(MOST_EVENTS).filter_map(|event| {
            let event = serde_json::from_value::<RawEvent>(event).ok();
            let event = event.and_then(|event| event.into_event(ids));
            unknown += u32::from(event.is_none());
            event
        });
        let events = events.collect();
        if unknown > 0 {
            tracing::warn!(count = unknown, "unknown match events left out");
        }
        let read = |score: Option<String>| score.as_deref().and_then(self::score);
        let phase = phase(&self.state.description);
        let (current, penalties) = match self.state.score {
            Some(score) => (read(score.current), read(score.penalties)),
            None => (None, None),
        };
        let observation = Observation {
            phase,
            minute: self.state.clock,
            score: current,
            penalties,
            events,
            statistics: statistics(self.statistics.unwrap_or_default(), ids),
        };
        let join = |parts: [Option<String>; 2]| {
            let parts: Vec<_> = parts.into_iter().filter_map(some_plain).collect();
            (!parts.is_empty()).then(|| parts.join(", "))
        };
        let venue = self.venue.and_then(|venue| join([venue.name, venue.city]));
        let weather = self.forecast;
        let weather = weather.and_then(|weather| join([weather.status, weather.temperature]));
        let details = MatchDetails {
            competition: competition(ids.league),
            round: some_plain(self.round),
            venue,
            referee: self.referee.and_then(|referee| some_plain(referee.name)),
            weather,
        };
        Info::State(observation, details)
    }
}

impl RawEvent {
    fn into_event(self, ids: &Ids) -> Option<Event> {
        let kind = match self.kind.as_str() {
            "Goal" => EventKind::Goal,
            "Own Goal" => EventKind::OwnGoal,
            "Penalty" => EventKind::PenaltyGoal,
            "Missed Penalty" => EventKind::MissedPenalty,
            "Yellow Card" => EventKind::YellowCard,
            "Red Card" => EventKind::RedCard,
            "Substitution" => EventKind::Substitution,
            "VAR Goal Confirmed" => EventKind::GoalConfirmed,
            "VAR Goal Cancelled" => EventKind::GoalCancelled,
            "VAR Goal Cancelled - Offside" => EventKind::GoalCancelledOffside,
            "VAR Penalty" => EventKind::PenaltyGiven,
            "VAR Penalty Cancelled" => EventKind::PenaltyCancelled,
            _ => return None,
        };
        Some(Event {
            minute: plain(&self.time),
            side: ids.side(self.team.id)?,
            kind,
            player: some_plain(self.player),
            other: some_plain(self.substituted.or(self.assist)),
        })
    }
}

fn statistics(teams: Vec<TeamStatistics>, ids: &Ids) -> Vec<(Statistic, [Option<f64>; 2])> {
    // The total of all shots is not in the reply.
    const KINDS: [(Statistic, &[&str]); 12] = [
        (Statistic::Possession, &["Possession"]),
        (Statistic::ExpectedGoals, &["Expected Goals"]),
        (
            Statistic::Shots,
            &["Shots on target", "Shots off target", "Blocked shots"],
        ),
        (Statistic::ShotsOnTarget, &["Shots on target"]),
        (Statistic::BigChances, &["Big Chances Created"]),
        (Statistic::Corners, &["Corners"]),
        (Statistic::Offsides, &["Offsides"]),
        (Statistic::Fouls, &["Fouls"]),
        (Statistic::YellowCards, &["Yellow cards"]),
        (Statistic::RedCards, &["Red cards"]),
        (Statistic::Passes, &["Total passes"]),
        (Statistic::Saves, &["Goalkeeper saves"]),
    ];
    let value = |side: usize, name: &str| {
        let team = teams
            .iter()
            .find(|team| ids.side(team.team.id) == Some(side))?;
        let value = team.statistics.iter().find(|s| s.display_name == name)?;
        value.value.as_f64()
    };
    let kinds = KINDS.iter().map(|(kind, names)| {
        let sum = |side| {
            names
                .iter()
                .map(|name| value(side, name))
                .sum::<Option<f64>>()
        };
        (*kind, [sum(0), sum(1)])
    });
    kinds
        .filter(|(_, values)| values.iter().any(Option::is_some))
        .collect()
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Lineups {
    home_team: RawLineup,
    away_team: RawLineup,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawLineup {
    formation: Option<String>,
    #[serde(default)]
    initial_lineup: Vec<Vec<Player>>,
    #[serde(default)]
    substitutes: Vec<Player>,
}

#[derive(Deserialize)]
struct Player {
    name: String,
}

impl Lineups {
    fn into_lineups(self) -> Option<[Lineup; 2]> {
        let names = |players: Vec<Player>| -> Vec<_> {
            let names = players.into_iter().take(MOST_PLAYERS);
            names.map(|player| plain(&player.name)).collect()
        };
        let lineups = [self.home_team, self.away_team].map(|lineup| Lineup {
            formation: some_plain(lineup.formation).filter(|formation| formation != "Unknown"),
            rows: lineup
                .initial_lineup
                .into_iter()
                .take(11)
                .map(names)
                .collect(),
            substitutes: names(lineup.substitutes),
        });
        // Before they are announced, the reply is empty.
        lineups
            .iter()
            .any(|lineup| lineup.rows.iter().any(|row| !row.is_empty()))
            .then_some(lineups)
    }
}

#[derive(Deserialize)]
struct Standings {
    #[serde(default)]
    groups: Vec<Group>,
}

#[derive(Deserialize)]
struct Group {
    standings: Vec<Standing>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Standing {
    position: u32,
    points: i32,
    team: Team,
    total: Total,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Total {
    games: u32,
    scored_goals: i32,
    received_goals: i32,
}

impl Standings {
    fn into_table(self, ids: &Ids) -> Vec<TableRow> {
        let has_club = |group: &Group| {
            let mut rows = group.standings.iter();
            rows.any(|row| ids.side(row.team.id).is_some())
        };
        let group = self.groups.into_iter().find(has_club);
        let rows = group.map(|group| group.standings).unwrap_or_default();
        let rows = rows.into_iter().take(MOST_ROWS).map(|row| TableRow {
            position: row.position,
            club: row.team.side().name().into(),
            is_in_match: ids.side(row.team.id).is_some(),
            played: row.total.games,
            goal_difference: row.total.scored_goals - row.total.received_goals,
            points: row.points,
        });
        rows.collect()
    }
}

/// A finished game that is not the match itself.
struct Finished {
    date: Timestamp,
    home_team: Team,
    away_team: Team,
    score: [u32; 2],
}

/// The source lists the current match too, with its live score, so it is dropped here.
fn finished(games: Vec<Value>, ids: &Ids) -> Vec<Finished> {
    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct Past {
        id: u64,
        date: Timestamp,
        state: FullState,
        home_team: Team,
        away_team: Team,
    }
    let games = games.into_iter().filter_map(|game| {
        let game = serde_json::from_value::<Past>(game).ok()?;
        let is_over = phase(&game.state.description).for_list() == MatchState::Finished;
        if game.id == ids.game || !is_over {
            return None;
        }
        Some(Finished {
            date: game.date,
            home_team: game.home_team,
            away_team: game.away_team,
            score: score(&game.state.score?.current?)?,
        })
    });
    let mut games: Vec<_> = games.collect();
    games.sort_by_key(|game| std::cmp::Reverse(game.date));
    games
}

impl MatchSource for Highlightly {
    fn matches(&self, date: Date, region: Region) -> Pending<Result<Vec<Match>, WebFailure>> {
        let highlightly = self.clone();
        Box::pin(async move { highlightly.list(date, region).await })
    }

    fn set_key(&self, key: Option<&Key>) {
        let key = key.and_then(|key| {
            let mut value = HeaderValue::from_str(key.reveal()).ok()?;
            value.set_sensitive(true);
            Some(value)
        });
        *self.key.write().unwrap_or_else(PoisonError::into_inner) = key;
        // Another key has its own quota, so the old one must not slow down its requests.
        *self.quota.lock().unwrap_or_else(PoisonError::into_inner) = None;
    }
}

#[cfg(test)]
mod tests {
    use super::super::web::tests::Stub;
    use super::*;
    use crate::app::status::{Status, tests::Silent};
    use jiff::tz::TimeZone;
    use serde_json::json;

    const QUOTA: &str = "x-ratelimit-requests-limit: 100\r\nx-ratelimit-requests-remaining: 63\r\n";

    fn source(stub: &Stub) -> (Highlightly, Status) {
        let (status, reporter) = Status::new(Arc::new(Silent));
        let source = Highlightly {
            endpoint: stub.address.clone(),
            ..Highlightly::new(Web::without_encryption(), reporter)
        };
        source.set_key(Key::new("secret").as_ref());
        (source, status)
    }

    fn date() -> Date {
        "2027-01-02".parse().unwrap()
    }

    fn game(home: (u64, &str), away: (u64, &str), league: u64) -> Value {
        json!({
            "id": 7, "round": "Regular Season - 19", "date": "2027-01-02T17:30:00.000Z",
            "state": {"clock": 61, "description": "Second half",
                "score": {"current": "8 - 9", "penalties": null}},
            "homeTeam": {"id": home.0, "name": home.1},
            "awayTeam": {"id": away.0, "name": away.1},
            "league": {"id": league, "name": "x"},
        })
    }

    fn page(games: &[Value], total: usize) -> String {
        json!({"data": games, "pagination": {"totalCount": total, "offset": 0, "limit": 100}})
            .to_string()
    }

    #[test]
    fn every_club_has_one_team_id_and_every_zone_exists() {
        for club in &crate::domain::clubs::CLUBS {
            assert_eq!(TEAMS.iter().filter(|(_, id)| *id == club.id).count(), 1);
        }
        let mut teams: Vec<_> = TEAMS.iter().map(|(team, _)| *team).collect();
        for (zone, others) in HOME_ZONES {
            assert!(TimeZone::get(zone).is_ok(), "{zone}");
            teams.extend(others);
        }
        teams.sort_unstable();
        assert!(teams.is_sorted_by(|a, b| a < b), "a team is listed twice");
    }

    #[tokio::test]
    async fn no_score_leaves_and_only_premier_league_clubs_are_kept() {
        let stub = Stub::start(|_| {
            let games = [
                game((36526, "Arsenal"), (999, " Wrexham\n"), 39079),
                // The names of a club, but not its ID.
                game((5, "Arsenal"), (6, "Chelsea W"), 594782),
                json!({"id": "broken"}),
            ];
            (200, QUOTA, page(&games, 3))
        });
        let (source, mut status) = source(&stub);
        let matches = source.matches(date(), Region::England).await.unwrap();
        assert_eq!(matches.len(), 1);
        let game = &matches[0];
        assert_eq!((game.home.name(), game.away.name()), ("Arsenal", "Wrexham"));
        assert_eq!(game.competition, Competition::FaCup);
        assert_eq!(game.state, MatchState::Playing);
        assert_eq!(game.zone, Some("Europe/London"));
        let shown = format!("{matches:?}");
        assert!(!shown.contains("8 - 9") && !shown.contains("61"));

        let requests = stub.requests.lock().unwrap();
        assert!(requests[0].starts_with(
            "GET /matches?countryName=England&date=2027-01-02&timezone=Europe%2FLondon&offset=0 "
        ));
        assert!(requests[0].contains("x-rapidapi-key: secret"));
        status.collect();
        let (_, quota) = status.quota(WebSource::Highlightly).unwrap();
        assert_eq!((quota.used, quota.limit), (37, 100));
        assert_eq!(source.requests_left(), Some(63));
        source.set_key(Key::new("another").as_ref());
        assert_eq!(source.requests_left(), None);
    }

    #[tokio::test]
    async fn further_pages_are_read() {
        let stub = Stub::start(|request| {
            let away = if request.contains("offset=0") { 1 } else { 2 };
            let game = game((36526, "Arsenal"), (away, &format!("Club {away}")), 33973);
            (200, "", page(&[game], 2))
        });
        let (source, _status) = source(&stub);
        let matches = source.matches(date(), Region::England).await.unwrap();
        let names: Vec<_> = matches.iter().map(|m| m.away.name()).collect();
        assert_eq!(names, ["Club 1", "Club 2"]);
        assert_eq!(stub.requests.lock().unwrap().len(), 2);
    }

    #[tokio::test]
    async fn stadium_zones_follow_the_home_club() {
        let stub = Stub::start(|_| {
            let mut last = game((461175, "Real Madrid"), (36526, "Arsenal"), 2486);
            last["round"] = "Final".into();
            let games = [
                game((461175, "Real Madrid"), (36526, "Arsenal"), 2486),
                game((36526, "Arsenal"), (461175, "Real Madrid"), 2486),
                game((468834, "Shakhtar Donetsk"), (36526, "Arsenal"), 2486),
                last,
            ];
            (200, "", page(&games, 4))
        });
        let (source, _status) = source(&stub);
        let matches = source.matches(date(), Region::World).await.unwrap();
        let zones: Vec<_> = matches.iter().map(|m| m.zone).collect();
        let expected = [Some("Europe/Madrid"), Some("Europe/London"), None, None];
        assert_eq!(zones, expected);
    }

    /// A source that already listed match 7, Arsenal at home to Wrexham in the FA Cup.
    async fn listed(reply: impl Fn(&str) -> String + Send + 'static) -> (Highlightly, Stub) {
        let stub = Stub::start(move |request| {
            let list = || page(&[game((36526, "Arsenal"), (999, "Wrexham"), 39079)], 1);
            let is_list = request.starts_with("GET /matches?");
            (200, QUOTA, if is_list { list() } else { reply(request) })
        });
        let (source, _) = source(&stub);
        source.matches(date(), Region::England).await.unwrap();
        (source, stub)
    }

    #[tokio::test]
    async fn a_match_is_read_with_what_the_reply_has() {
        let (source, stub) = listed(|_| {
            json!([{
                "id": 7, "round": "Round 3", "venue": {"name": "The  Stadium", "city": null},
                "referee": {"name": null},
                "state": {"clock": 45, "description": "Half time",
                    "score": {"current": "2 - 1", "penalties": null}},
                "events": [
                    {"team": {"id": 36526}, "time": "12", "type": "Own Goal", "player": "A"},
                    {"team": {"id": 999}, "time": "45+2", "type": "Substitution",
                        "player": "Off", "substituted": "On", "assist": null},
                    {"team": {"id": 999}, "time": "46", "type": "Something New"},
                    {"team": {"id": 5}, "time": "46", "type": "Goal"},
                    {"odd": true}
                ],
                "statistics": [
                    {"team": {"id": 999}, "statistics": [
                        {"displayName": "Possession", "value": 0.4},
                        {"displayName": "Shots on target", "value": 3},
                        {"displayName": "Unheard of", "value": 9}]},
                    {"team": {"id": 36526}, "statistics": [
                        {"displayName": "Shots on target", "value": 5},
                        {"displayName": "Shots off target", "value": 2},
                        {"displayName": "Blocked shots", "value": 1}]}
                ]
            }])
            .to_string()
        })
        .await;
        let Info::State(seen, details) = source.read("7", Item::State).await.unwrap() else {
            panic!("not a match state");
        };
        assert_eq!((seen.phase, seen.minute), (Phase::HalfTime, Some(45)));
        assert_eq!((seen.score, seen.penalties), (Some([2, 1]), None));
        assert_eq!(seen.events.len(), 2);
        let change = &seen.events[1];
        assert_eq!((change.side, change.minute.as_str()), (1, "45+2"));
        assert_eq!(change.other.as_deref(), Some("On"));
        let expected = [
            (Statistic::Possession, [None, Some(0.4)]),
            (Statistic::Shots, [Some(8.0), None]),
            (Statistic::ShotsOnTarget, [Some(5.0), Some(3.0)]),
        ];
        assert_eq!(seen.statistics, expected);
        assert_eq!(details.venue.as_deref(), Some("The Stadium"));
        assert_eq!((details.referee, details.weather), (None, None));
        assert_eq!(source.requests_left(), Some(63));
        assert!(stub.requests.lock().unwrap()[1].starts_with("GET /matches/7 "));
    }

    #[tokio::test]
    async fn unknown_states_and_empty_replies_are_not_failures() {
        let (source, _stub) = listed(|request| {
            if request.starts_with("GET /lineups/7 ") {
                let team = json!({"formation": "Unknown", "initialLineup": [], "substitutes": []});
                json!({"homeTeam": team, "awayTeam": team}).to_string()
            } else if request.starts_with("GET /standings?leagueId=39079&season=0 ") {
                json!({"groups": []}).to_string()
            } else {
                json!([{"state": {"description": "Aliens", "clock": null}}]).to_string()
            }
        })
        .await;
        let Info::State(seen, _) = source.read("7", Item::State).await.unwrap() else {
            panic!("not a match state");
        };
        assert_eq!((seen.phase, seen.score), (Phase::Unknown, None));
        let lineups = source.read("7", Item::Lineups).await;
        assert_eq!(lineups, Ok(Info::Lineups(None)));
        let table = source.read("7", Item::Table).await;
        assert_eq!(table, Ok(Info::Table(Vec::new())));
        let unlisted = source.read("8", Item::State).await;
        assert_eq!(unlisted, Err(WebFailure::Unusable));
    }

    #[tokio::test]
    async fn the_match_itself_never_appears_among_past_games() {
        let (source, _stub) = listed(|_| {
            let past = |id: u64, date: &str, home: (u64, &str), away: (u64, &str), score: &str| {
                let mut past = game(home, away, 39079);
                past["id"] = id.into();
                past["date"] = format!("{date}T15:00:00.000Z").into();
                past["state"]["description"] = "Finished".into();
                past["state"]["score"]["current"] = score.into();
                past
            };
            let (arsenal, wrexham) = ((36526, "Arsenal"), (999, "Wrexham"));
            let mut other_live = past(4, "2027-01-01", arsenal, wrexham, "9 - 9");
            other_live["state"]["description"] = "First half".into();
            json!([
                past(7, "2027-01-02", arsenal, wrexham, "9 - 8"),
                past(1, "2026-08-01", arsenal, wrexham, "2 - 0"),
                other_live,
                past(2, "2026-10-01", wrexham, arsenal, "3 - 1"),
            ])
            .to_string()
        })
        .await;
        let last_five = source.read("7", Item::LastFive(0)).await;
        let expected = vec![GameResult::Lost, GameResult::Won];
        assert_eq!(last_five, Ok(Info::LastFive(0, expected)));
        let Info::Meetings(games) = source.read("7", Item::Meetings).await.unwrap() else {
            panic!("not past games");
        };
        let scores: Vec<_> = games.iter().map(|game| game.score).collect();
        assert_eq!(scores, [[3, 1], [2, 0]]);
    }

    #[tokio::test]
    async fn a_match_is_found_by_one_club() {
        let (source, stub) = listed(|_| unreachable!()).await;
        let arsenal = by_id("arsenal").unwrap();
        let games = source.find(arsenal, false, date()).await.unwrap();
        assert_eq!(games[0].id, "7");
        let request = &stub.requests.lock().unwrap()[1];
        let expected = "GET /matches?awayTeamId=36526&date=2027-01-02&timezone=Europe%2FLondon ";
        assert!(request.starts_with(expected));
    }

    #[tokio::test]
    async fn each_failure_is_told_apart_and_becomes_a_problem() {
        let failures = [
            (401, WebFailure::KeyRefused),
            (403, WebFailure::KeyRefused),
            (429, WebFailure::QuotaUsedUp),
            (302, WebFailure::Unusable),
            (500, WebFailure::Unusable),
            (200, WebFailure::Unusable),
        ];
        for (code, failure) in failures {
            let stub = Stub::start(move |_| (code, "", "secret detail".into()));
            let (source, mut status) = source(&stub);
            let result = source.matches(date(), Region::World).await;
            assert_eq!(result, Err(failure));
            status.collect();
            let problem = Problem::WebFailed(WebSource::Highlightly, failure);
            assert_eq!(status.problems.list[0].problem, problem);
        }
        let stub = Stub::start(|_| unreachable!());
        let (source, _status) = source(&stub);
        source.set_key(None);
        let result = source.matches(date(), Region::World).await;
        assert_eq!(result, Err(WebFailure::NotConfigured));
        assert!(stub.requests.lock().unwrap().is_empty());
    }
}
