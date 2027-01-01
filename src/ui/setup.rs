//! Match setup: choosing the match and checking the session settings before Start.

use iced::widget::{
    Column, Id, Space, button, column, container, pick_list, row, scrollable, text,
};
use iced::widget::{rich_text, span, text::Span, text::Wrapping, toggler};
use iced::{Alignment, Element, Fill, FillPortion, padding};
use jiff::tz::TimeZone;
use jiff::{Timestamp, civil::Date};
use std::path::Path;

use super::{App, AudioSource, Dialog, Message, Topic, local_time, shell, style};
use crate::app::match_list::MatchList;
use crate::app::rosters::{SheetProblem, Squad};
use crate::domain::clubs::{CLUBS, Club, Side};
use crate::domain::matches::{Competition, Match, MatchStatus};
use crate::domain::roster::{ClubRoster, Page};
use crate::domain::web::{WebFailure, WebSource};

/// To the start of the match names. The times begin there too, so that the time left still fits in
/// the smallest dialog.
const INDENT: f32 = 32.0;
const TIME_WIDTH: f32 = 110.0;
const LICENSE: &str = "https://creativecommons.org/licenses/by-sa/4.0/";

impl std::fmt::Display for Club {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.name)
    }
}

/// The clubs picked so far with **Choose clubs…**, home first.
pub type ByHand = [Option<&'static Club>; 2];

pub fn view(app: &App) -> Element<'_, Message> {
    let now = Timestamp::now();
    let zone = TimeZone::system();
    let list = &app.matches;
    let today = now.to_zoned(zone.clone());
    let heading = row![
        text("Match setup").size(20).font(style::BOLD).width(Fill),
        text(today.strftime("%A %-d %B · %H:%M").to_string()).style(style::muted),
    ]
    .align_y(Alignment::Center);
    let ways = row![
        button("Choose clubs…")
            .style(style::outlined(app.by_hand.is_some()))
            .on_press(Message::ChooseClubs),
        button("Load match sheet…")
            .style(style::outlined(false))
            .on_press(Message::PickSheet),
        last_used(list),
    ]
    .spacing(8);
    let clubs_card = style::card(
        text("Choose clubs").size(15).font(style::BOLD).into(),
        column![ways, app.by_hand.map(by_hand)].spacing(12),
    );
    let is_tomorrow = list.day.as_ref().is_some_and(|day| day.is_tomorrow);
    let day = if is_tomorrow {
        "Tomorrow’s matches"
    } else {
        "Today’s matches"
    };
    let match_title = row![
        container(title(app, day, Topic::Match)).width(Fill),
        button(text("Refresh").size(12))
            .padding([3, 10])
            .style(style::outlined(false))
            .on_press_maybe((!list.is_loading).then_some(Message::RefreshMatches)),
    ]
    .align_y(Alignment::Center);
    let match_card = style::card(
        match_title.into(),
        column![
            container(matches(list, now, &zone)).height(Fill),
            hides_result(app).then(|| {
                text("Info hides the result until you press Show.")
                    .size(12)
                    .style(style::muted)
            }),
        ]
        .spacing(12),
    )
    .height(Fill);
    let squads = squads(app).unwrap_or_else(|| note("Choose a match to get its squads."));
    let has_sheet = list
        .choice
        .as_ref()
        .is_some_and(|choice| choice.sheet.is_some());
    let has_match = list.choice.is_some();
    let refresh = (has_match && !has_sheet).then(|| {
        let can_refresh = !app.rosters.is_loading;
        button("Refresh squads")
            .style(style::outlined(false))
            .on_press_maybe(can_refresh.then_some(Message::RefreshSquads))
    });
    let advanced = button("Advanced")
        .style(style::outlined(false))
        .on_press_maybe(has_match.then_some(Message::Open(Dialog::Advanced)));
    let squads = column![squads, row![refresh, advanced].spacing(8)].spacing(10);
    let others = column![
        style::card(title(app, "Squads", Topic::Squads), squads),
        style::card(
            text("Session settings").size(15).font(style::BOLD).into(),
            session_settings(app)
        ),
    ]
    .spacing(12);
    let actions = row![
        button("Done")
            .style(style::outlined(false))
            .on_press(Message::CloseDialog),
        Space::new().width(Fill),
        button(text("Start").center())
            .width(90)
            .on_press(Message::StartOrStop),
    ];
    column![
        heading,
        clubs(app, now, &zone),
        row![
            container(column![clubs_card, match_card].spacing(12)).width(FillPortion(3)),
            scrollable(others)
                .spacing(4)
                .width(FillPortion(2))
                .height(Fill),
        ]
        .spacing(12)
        .height(Fill),
        actions,
    ]
    .spacing(14)
    .padding(20)
    .into()
}

fn title<'a>(app: &App, name: &'a str, topic: Topic) -> Element<'a, Message> {
    let name = text(name).size(15).font(style::BOLD);
    shell::with_help(name.into(), topic, app.display)
}

pub const LIST_ID: Id = Id::new("matches");

/// `None` is the row **No match**.
pub fn row_id(game: Option<&str>) -> Id {
    game.map_or(Id::new("no-match"), |id| Id::from(format!("match-{id}")))
}

fn note<'a>(message: impl text::IntoFragment<'a>) -> Element<'a, Message> {
    text(message).style(style::muted).into()
}

/// The clubs of the next session in large text, home first, and what is known about the match.
fn clubs<'a>(app: &'a App, now: Timestamp, zone: &TimeZone) -> Element<'a, Message> {
    // Less room for the cards, less for the names.
    let size = if app.dialog_size(Dialog::Setup).height < 620.0 {
        20
    } else {
        30
    };
    let name = |name| text(name).size(size).font(style::BOLD);
    let Some(choice) = &app.matches.choice else {
        return column![name("No match"), note("Choose clubs or a match below.")]
            .align_x(Alignment::Center)
            .width(Fill)
            .into();
    };
    let about = match (&choice.game, &choice.sheet) {
        (Some(game), _) => {
            let (now, today) = (now.as_second(), now.to_zoned(zone.clone()).date());
            let status = game.status(now);
            let time =
                (status != MatchStatus::TimeUnknown).then(|| kickoff(game.kickoff, zone, today));
            let parts = [Some(competition_name(game.competition).into()), time];
            let parts = parts.into_iter().flatten().chain([status_name(status)]);
            parts.collect::<Vec<_>>().join(" · ")
        }
        (None, Some(sheet)) => file_name(&sheet.path),
        (None, None) => "Clubs chosen by hand".into(),
    };
    column![
        row![
            name(choice.home.name()).width(Fill).align_x(Alignment::End),
            text("vs").size(size * 2 / 3).style(style::muted),
            name(choice.away.name()).width(Fill),
        ]
        .spacing(16)
        .align_y(Alignment::Center),
        note(about),
    ]
    .align_x(Alignment::Center)
    .width(Fill)
    .into()
}

/// The clubs or the match sheet of the last session, if the list cannot offer them.
fn last_used(list: &MatchList) -> Option<Element<'_, Message>> {
    list.failure?;
    let (home, away) = list.last.as_ref()?;
    let clubs = format!("{} – {}", home.name(), away.name());
    let used = list.last_sheet.as_deref().map_or(clubs, file_name);
    let used = button(text(format!("Last used: {used}")))
        .style(style::outlined(false))
        .on_press(Message::UseLast);
    Some(used.into())
}

fn matches<'a>(list: &'a MatchList, now: Timestamp, zone: &TimeZone) -> Element<'a, Message> {
    let none = choice_row(
        list.choice.is_none(),
        column![
            text("No match"),
            text("Captions only, without names to check.")
                .size(12)
                .style(style::muted),
        ]
        .spacing(2)
        .into(),
    )
    .on_press(Message::NoMatch);
    let mut lines = Column::new()
        .spacing(6)
        .padding(padding::right(16))
        .push(container(none).id(row_id(None)));
    if list.is_loading {
        lines = lines.push(note("Finding matches…"));
    }
    if let Some(failure) = list.failure {
        lines = lines
            .push(text(failure_message(
                failure,
                WebSource::Highlightly,
                "matches",
            )))
            .push(
                button("Try again")
                    .style(style::outlined(false))
                    .on_press(Message::RefreshMatches),
            );
    }
    let Some(day) = &list.day else {
        return scrollable(lines)
            .id(LIST_ID)
            .width(Fill)
            .height(Fill)
            .into();
    };
    if day.matches.is_empty() && !list.is_loading {
        lines = lines.push(note("No matches today or tomorrow."));
    }
    if day.is_partial {
        lines = lines.push(note("Some matches could not be loaded."));
    }
    if day.is_tomorrow {
        lines = lines.push(note("No match is left today. These are tomorrow’s."));
    }
    if !day.matches.is_empty() {
        let heading = |name| text(name).size(12).style(style::muted).width(TIME_WIDTH);
        lines = lines.push(
            row![heading("Your time"), heading("Stadium time")].padding(padding::left(INDENT)),
        );
    }
    let today = now.to_zoned(zone.clone()).date();
    let chosen = list.choice.as_ref().and_then(|choice| choice.game.as_ref());
    let mut competition = None;
    for game in &day.matches {
        if competition.replace(game.competition) != Some(game.competition) {
            let name = text(competition_name(game.competition).to_uppercase())
                .size(12)
                .font(style::BOLD);
            lines = lines.push(container(name).padding(padding::top(8)));
        }
        let is_chosen = chosen.is_some_and(|chosen| chosen.id == game.id);
        let line = line(game, is_chosen, now.as_second(), today, zone);
        lines = lines.push(container(line).id(row_id(Some(&game.id))));
    }
    scrollable(lines)
        .id(LIST_ID)
        .width(Fill)
        .height(Fill)
        .into()
}

fn line<'a>(
    game: &'a Match,
    is_chosen: bool,
    now: i64,
    today: Date,
    zone: &TimeZone,
) -> Element<'a, Message> {
    let status = game.status(now);
    let is_known = status != MatchStatus::TimeUnknown;
    let time = |zone: Option<&TimeZone>| {
        let zone = zone.filter(|_| is_known);
        let shown = zone.map_or("–".into(), |zone| kickoff(game.kickoff, zone, today));
        text(shown).width(TIME_WIDTH)
    };
    let stadium = game.zone.and_then(|name| TimeZone::get(name).ok());
    let details = column![
        text(format!("{} – {}", game.home.name(), game.away.name())),
        row![
            time(Some(zone)),
            time(stadium.as_ref()),
            text(status_name(status)).wrapping(Wrapping::None)
        ],
    ]
    .spacing(2);
    let details = container(details);
    let details = if status.is_over() {
        details.style(|theme| container::Style {
            text_color: style::muted(theme).color,
            ..container::Style::default()
        })
    } else {
        details
    };
    choice_row(is_chosen, details.into())
        .on_press_with(|| Message::ChooseMatch(game.id.clone()))
        .into()
}

fn choice_row(is_chosen: bool, content: Element<'_, Message>) -> button::Button<'_, Message> {
    let mark = if is_chosen { "◉" } else { "○" };
    button(row![text(mark).width(22), content])
        .width(Fill)
        .padding([4, 10])
        .style(style::choice(is_chosen))
}

/// Whether Info covers the result of the chosen match.
fn hides_result(app: &App) -> bool {
    let choice = app.matches.choice.as_ref();
    let game = choice.and_then(|choice| choice.game.as_ref());
    let status = game.map(|game| game.status(Timestamp::now().as_second()));
    app.settings.match_info && status == Some(MatchStatus::Finished)
}

pub fn competition_name(competition: Competition) -> &'static str {
    match competition {
        Competition::PremierLeague => "Premier League",
        Competition::FaCup => "FA Cup",
        Competition::LeagueCup => "League Cup",
        Competition::ChampionsLeague => "Champions League",
        Competition::EuropaLeague => "Europa League",
        Competition::ConferenceLeague => "Conference League",
        Competition::Other => "Other",
    }
}

fn status_name(status: MatchStatus) -> String {
    match status {
        MatchStatus::In(seconds) => {
            // Rounded up, so that a match about to start is never “in 0 min”.
            let minutes = (seconds + 59) / 60;
            match (minutes / 60, minutes % 60) {
                (0, minutes) => format!("in {minutes} min"),
                (hours, 0) => format!("in {hours} h"),
                (hours, minutes) => format!("in {hours} h {minutes:02}"),
            }
        }
        MatchStatus::TimeUnknown => "Time not announced".into(),
        MatchStatus::Playing => "Playing now".into(),
        MatchStatus::Finished => "Finished".into(),
        MatchStatus::Postponed => "Postponed".into(),
        MatchStatus::Cancelled => "Cancelled".into(),
        MatchStatus::Abandoned => "Abandoned".into(),
    }
}

/// The time in a zone, with the weekday if it is not today on this Mac.
fn kickoff(at: i64, zone: &TimeZone, today: Date) -> String {
    let Ok(at) = Timestamp::from_second(at) else {
        return "–".into();
    };
    let at = at.to_zoned(zone.clone());
    let format = if at.date() == today {
        "%H:%M"
    } else {
        "%a %H:%M"
    };
    at.strftime(format).to_string()
}

/// `what` is what could not be loaded.
pub fn failure_message(failure: WebFailure, source: WebSource, what: &str) -> String {
    let name = source.name();
    // Only the Highlightly key can be typed in the app.
    if source == WebSource::Wikipedia && failure == WebFailure::NotConfigured {
        return format!("To load {what}, add a contact for {name} in the config file.");
    }
    let place = match source {
        WebSource::Highlightly => "Settings → General",
        WebSource::Guardian | WebSource::Wikipedia => "the config file",
    };
    let why = match failure {
        WebFailure::NotConfigured => {
            return format!("To load {what}, add a key for {name} in {place}.");
        }
        WebFailure::KeyRefused => {
            return format!("{name} did not accept the key. Check it in {place}.");
        }
        WebFailure::QuotaUsedUp => {
            return format!("No more updates today. The daily requests to {name} are used up.");
        }
        WebFailure::Unreachable => "cannot be reached.",
        WebFailure::TimedOut => "did not reply in time.",
        WebFailure::Busy => "is busy. Try again in a minute.",
        WebFailure::Unusable => "sent no usable reply.",
    };
    format!("Could not load {what}. {name} {why}")
}

pub fn file_name(path: &Path) -> String {
    let name = path.file_name().unwrap_or_default();
    name.to_string_lossy().into_owned()
}

fn sheet_message(problem: SheetProblem) -> &'static str {
    match problem {
        SheetProblem::Unreadable => "cannot be read as a match sheet.",
        SheetProblem::UnknownVersion => "has a schema version this app does not know.",
        SheetProblem::IncompleteTeam => "lacks a team’s name, manager or players.",
        SheetProblem::SameTeam => "has the same team twice.",
    }
}

/// An entry of **Change…**.
#[derive(Debug, Clone, PartialEq)]
struct Opponent {
    index: Option<usize>,
    name: String,
}

impl std::fmt::Display for Opponent {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.name)
    }
}

/// What is known about the names of both clubs, and the credits for them.
fn squads(app: &App) -> Option<Element<'_, Message>> {
    let small = |message: String| text(message).size(12);
    let problem = app
        .sheet_problem
        .as_ref()
        .map(|(path, problem)| text(format!("{} {}", file_name(path), sheet_message(*problem))));
    let Some(choice) = &app.matches.choice else {
        return problem.map(Into::into);
    };
    let rosters = &app.rosters;
    if let Some(sheet) = &choice.sheet {
        let used = small(format!("Names from {}", file_name(&sheet.path)));
        return Some(column![problem, used].spacing(6).into());
    }
    if rosters.is_loading {
        let line = small("Fetching squads…".into());
        return Some(column![problem, line].spacing(6).into());
    }
    let sides = [&choice.home, &choice.away]
        .into_iter()
        .zip(&rosters.squads);
    let pages = || {
        let rosters = rosters.squads.iter().filter_map(|squad| squad.roster());
        rosters.filter_map(|roster| roster.source.as_ref())
    };
    let oldest = pages().map(|page| page.fetched).min();
    let state = match oldest.filter(|_| rosters.is_ready()) {
        Some(at) => {
            let names = if rosters.has_lineups() {
                "Matchday lineup, squads"
            } else {
                "Full squads,"
            };
            format!("{names} fetched {}", local_time(at, "%-d %b %H:%M"))
        }
        None => "Without both squads, names cannot be checked.".into(),
    };
    let mut lines = column![problem, small(state)].spacing(6);
    for (index, (side, squad)) in sides.enumerate() {
        let message = match (squad.failure, squad.roster()) {
            (
                Some(_),
                Some(ClubRoster {
                    source: Some(page), ..
                }),
            ) => Some(format!(
                "{}: Could not refresh. Using squads from {}.",
                side.name(),
                local_time(page.fetched, "%-d %b %H:%M")
            )),
            (Some(failure), _) => {
                let what = format!("the squad of {}", side.name());
                Some(failure_message(failure, WebSource::Wikipedia, &what))
            }
            (None, None) => Some(format!("No squad found for {}.", side.name())),
            (None, Some(_)) => None,
        };
        lines = lines.push(message.map(small));
        if matches!(side, Side::Other(_)) && !squad.found.is_empty() {
            lines = lines.push(opponent(index, side, squad));
        }
    }
    if oldest.is_some() {
        lines = lines.push(credits(pages()));
    }
    Some(lines.into())
}

/// The club found for an opponent outside the league, and the others it could be.
fn opponent<'a>(index: usize, side: &Side, squad: &'a Squad) -> Element<'a, Message> {
    let found = squad
        .found
        .iter()
        .enumerate()
        .map(|(index, roster)| Opponent {
            index: Some(index),
            name: roster.club.clone(),
        });
    let none = Opponent {
        index: None,
        name: "None of these".into(),
    };
    let others: Vec<_> = found
        .chain([none])
        .filter(|other| other.index != squad.selected)
        .collect();
    let used = squad
        .roster()
        .map_or("None of these", |roster| &roster.club);
    row![
        text(format!("Squad for {}: {used}", side.name())).size(12),
        pick_list(others, None::<Opponent>, move |other| {
            Message::Opponent(index, other.index)
        })
        .placeholder("Change…")
        .text_size(12)
        .padding([3, 10]),
    ]
    .spacing(8)
    .align_y(Alignment::Center)
    .into()
}

fn link<'a>(name: &'a str, address: &str) -> Span<'a, String> {
    span(name).underline(true).link(address.to_owned())
}

fn credits<'a>(pages: impl Iterator<Item = &'a Page>) -> Element<'a, Message> {
    let mut spans = vec![span("Names from Wikipedia: ")];
    for page in pages {
        spans.extend([link(&page.title, &page.link), span(" · ")]);
    }
    spans.push(link("CC BY-SA 4.0", LICENSE));
    rich_text(spans)
        .size(12)
        .style(style::muted)
        .on_link_click(Message::OpenLink)
        .width(Fill)
        .into()
}

/// The Korean page of each person. Their titles are the Korean names.
pub fn korean_credits(app: &App) -> Element<'_, Message> {
    let rosters = app.rosters.squads.iter().filter_map(|squad| squad.roster());
    let mut spans = Vec::new();
    for person in rosters.flat_map(|roster| &roster.people) {
        if let Some(korean) = &person.korean {
            spans.extend([link(&korean.title, &korean.link), span(" · ")]);
        }
    }
    spans.pop();
    if spans.is_empty() {
        spans.push(span("No Korean names."));
    }
    let names = rich_text(spans)
        .size(12)
        .on_link_click(Message::OpenLink)
        .width(Fill);
    container(scrollable(container(names).padding(padding::right(16))))
        .max_height(180)
        .into()
}

fn by_hand(picked: ByHand) -> Element<'static, Message> {
    let choose = |side: usize| {
        let other = picked[1 - side];
        let clubs: Vec<_> = CLUBS.iter().filter(|club| Some(*club) != other).collect();
        pick_list(clubs, picked[side], move |club| {
            Message::ChooseClub(side, club)
        })
        .placeholder(["Home club", "Away club"][side])
        .width(220)
    };
    row![choose(0), text("–"), choose(1)]
        .spacing(8)
        .align_y(Alignment::Center)
        .into()
}

fn session_settings(app: &App) -> Element<'_, Message> {
    let help = |name, topic| shell::with_help(text(name).into(), topic, app.display);
    column![
        style::pair(
            help("Audio source", Topic::AudioSource),
            pick_list(
                [AudioSource::SystemAudio, AudioSource::Microphone],
                Some(app.settings.audio_source),
                Message::AudioSource,
            )
        ),
        style::pair(
            help("Name checking", Topic::NameChecking),
            shell::name_switch(app)
        ),
        shell::needs_match(app),
        style::pair(
            help("Korean translation", Topic::KoreanTranslation),
            shell::korean_choice(app)
        ),
        style::pair(
            help("Match info", Topic::MatchInfo),
            toggler(app.settings.match_info).on_toggle(Message::MatchInfo),
        ),
        style::pair(help("Record", Topic::Record), shell::record_switch(app)),
    ]
    .spacing(10)
    .into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kickoff_times_follow_each_zone_across_a_clock_change() {
        let zone = |name| TimeZone::get(name).unwrap();
        let time = |at: &str, name, today: &str| {
            let at: Timestamp = at.parse().unwrap();
            kickoff(at.as_second(), &zone(name), today.parse().unwrap())
        };
        // British clocks go forward on 28 March 2027, and Seoul's never change.
        let (before, after) = ("2027-03-27T15:00:00Z", "2027-03-28T14:00:00Z");
        assert_eq!(time(before, "Europe/London", "2027-03-27"), "15:00");
        assert_eq!(time(after, "Europe/London", "2027-03-28"), "15:00");
        assert_eq!(time(before, "Asia/Seoul", "2027-03-27"), "Sun 00:00");
        assert_eq!(time(after, "Asia/Seoul", "2027-03-28"), "23:00");
    }

    #[test]
    fn the_time_left_is_never_zero() {
        let left = |seconds| status_name(MatchStatus::In(seconds));
        assert_eq!(left(1), "in 1 min");
        assert_eq!(left(25 * 60), "in 25 min");
        assert_eq!(left(2 * 3600), "in 2 h");
        assert_eq!(left(5 * 3600 + 5 * 60), "in 5 h 05");
    }

    #[test]
    fn each_failure_has_its_own_message() {
        use WebFailure::*;
        let all = [
            NotConfigured,
            KeyRefused,
            QuotaUsedUp,
            Unreachable,
            TimedOut,
            Busy,
            Unusable,
        ];
        let mut messages = all
            .map(|failure| failure_message(failure, WebSource::Highlightly, "matches"))
            .to_vec();
        messages.sort_unstable();
        messages.dedup();
        assert_eq!(messages.len(), all.len());
    }
}
