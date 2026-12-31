//! The Info panel: match strip, Match data with its sidebar, and Live text.

use iced::widget::{
    Column, button, column, container, pick_list, rich_text, row, scrollable, span, text, tooltip,
};
use iced::{Alignment, Element, Fill, FillPortion, padding};
use jiff::Timestamp;

use super::setup::{competition_name, failure_message};
use super::{App, INFO_ID, Message, local_time, style};
use crate::app::match_info::{InfoProblem, Shown};
use crate::app::settings::{InfoItem, InfoTab};
use crate::domain::live_text::{BlockKind, Blog, Post};
use crate::domain::match_info::{Event, EventKind, GameResult, Lineup, Phase, Statistic};
use crate::domain::matches::Match;
use crate::domain::web::WebSource;

const NARROW: f32 = 420.0;
const BBC_SPORT: &str = "https://www.bbc.co.uk/sport/football/scores-fixtures";

const ITEMS: [InfoItem; 6] = [
    InfoItem::Lineups,
    InfoItem::Events,
    InfoItem::Statistics,
    InfoItem::Table,
    InfoItem::Form,
    InfoItem::MatchDetails,
];

impl std::fmt::Display for InfoItem {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Lineups => "Lineups",
            Self::Events => "Events",
            Self::Statistics => "Statistics",
            Self::Table => "Table",
            Self::Form => "Form",
            Self::MatchDetails => "Match details",
        })
    }
}

/// How many lines the open page has, if new ones arrive at its top.
pub fn lines_above(app: &App) -> usize {
    match (app.settings.info_tab, app.settings.info_item) {
        (InfoTab::MatchData, InfoItem::Events) => app
            .info
            .shown()
            .map_or(0, |shown| shown.observation.events.len()),
        (InfoTab::MatchData, _) => 0,
        (InfoTab::LiveText, _) => app.live.posts().len(),
    }
}

pub fn view(app: &App, width: f32) -> Element<'_, Message> {
    let size = app.settings.caption_size as f32;
    let narrow = width < NARROW;
    let (open_tab, open_item) = (app.settings.info_tab, app.settings.info_item);
    let content = match open_tab {
        InfoTab::LiveText => live_text(app, size),
        InfoTab::MatchData => match open_item {
            InfoItem::Lineups => lineups(app, size, narrow),
            InfoItem::Events => events(app, size),
            InfoItem::Statistics => statistics(app, size),
            InfoItem::Table => table(app, size),
            InfoItem::Form => form(app, size),
            InfoItem::MatchDetails => details(app, size),
        },
    };
    let is_covered = hides_result(app);
    let content = if is_covered {
        cover(app, size)
    } else {
        content
    };
    let content = scrollable(container(content).padding(10).width(Fill))
        .id(INFO_ID)
        .height(Fill)
        .on_scroll(|view| {
            Message::InfoScrolled(view.absolute_offset().y, view.content_bounds().height)
        });
    let main: Element<'_, Message> = match open_tab {
        _ if is_covered => content.into(),
        InfoTab::LiveText => content.into(),
        InfoTab::MatchData if narrow => column![
            container(pick_list(ITEMS, Some(open_item), Message::InfoItem)).padding([0, 10]),
            content
        ]
        .into(),
        InfoTab::MatchData => row![
            // Short panels, such as in 3 rows, cannot fit every item.
            scrollable(
                Column::with_children(ITEMS.map(|item| {
                    button(text(item.to_string()))
                        .width(Fill)
                        .padding([5, 8])
                        .style(style::choice(open_item == item))
                        .on_press(Message::InfoItem(item))
                        .into()
                }))
                .padding(4),
            )
            .width(120)
            .height(Fill),
            content
        ]
        .into(),
    };
    let updated = match (open_tab, app.info.shown()) {
        (InfoTab::LiveText, _) => "The Guardian".into(),
        (InfoTab::MatchData, None) => "Highlightly".into(),
        (InfoTab::MatchData, Some(shown)) => {
            format!("Updated {} · Highlightly", local_time(shown.at, "%H:%M"))
        }
    };
    let footer = row![
        text(updated).size(12).style(style::muted).width(Fill),
        tooltip(
            button(text("Open BBC Sport").size(12))
                .padding([2, 8])
                .style(style::outlined(false))
                .on_press_with(|| Message::OpenLink(BBC_SPORT.into())),
            container(text("Opens in the browser, without the Info delay.").size(12))
                .padding([4, 8])
                .style(style::boxed),
            tooltip::Position::Top,
        ),
    ]
    .padding([6, 10]);
    column![
        strip(app, size),
        container(main).height(Fill),
        container(footer).style(style::surface)
    ]
    .into()
}

/// Only when there is a result to cover.
fn hides_result(app: &App) -> bool {
    let has_content = app.info.game().is_some() || app.live.blog().is_some();
    has_content && app.info.hides_result(Timestamp::now())
}

fn cover(app: &App, size: f32) -> Element<'_, Message> {
    let why = if app.info.game().is_some() {
        "This match is over. Info would show the result."
    } else {
        "This match may be over. Info could show the result."
    };
    column![
        note(why, size),
        button("Show")
            .style(style::outlined(false))
            .on_press(Message::ShowResult),
    ]
    .spacing(8)
    .into()
}

fn strip(app: &App, size: f32) -> Element<'_, Message> {
    let small = size * 0.75;
    let tab = |tab, name| {
        button(name)
            .padding([4, 12])
            .style(style::outlined(app.settings.info_tab == tab))
            .on_press(Message::InfoTab(tab))
    };
    let shown = app.info.shown();
    let game = app.info.game();
    let [home, away] = names(app);
    let score = shown.filter(|_| !hides_result(app)).and_then(score);
    let middle = match (&score, game) {
        (Some(score), _) => score.clone(),
        (None, Some(game)) => local_time(game.kickoff, "%H:%M"),
        (None, None) => "–".into(),
    };
    let state = match shown {
        Some(shown) => state(shown, hides_result(app)),
        None if app.info.problem().is_some() => None,
        None if game.is_none() => Some("Finding the match…".into()),
        None if app.info.is_holding_back() => Some(format!(
            "The score follows after the Info delay of {} seconds.",
            app.settings.info_delay
        )),
        None => Some("Loading…".into()),
    };
    let problem = app
        .info
        .problem()
        .map(|problem| problem_line(problem_message(problem), Message::TryInfoAgain, small));
    column![
        text(format!("{home}  {middle}  {away}"))
            .size(size * 1.15)
            .font(style::BOLD),
        state.map(|state| text(state).size(size)),
        game.map(|game| text(times(game, shown)).size(small).style(style::muted)),
        problem,
        row![
            tab(InfoTab::MatchData, "Match data"),
            tab(InfoTab::LiveText, "Live text"),
        ]
        .spacing(6),
    ]
    .spacing(4)
    .padding(10)
    .into()
}

fn problem_line<'a>(message: String, again: Message, size: f32) -> Element<'a, Message> {
    row![
        text(message).size(size).width(Fill),
        button(text("Try again").size(12))
            .padding([2, 8])
            .style(style::outlined(false))
            .on_press(again),
    ]
    .spacing(8)
    .align_y(Alignment::Center)
    .into()
}

/// Home first, as the match has it once it is found.
fn names(app: &App) -> [&str; 2] {
    let choice = app.info.choice();
    match (app.info.game(), choice) {
        (Some(game), _) => [game.home.name(), game.away.name()],
        (None, Some(choice)) => [choice.home.name(), choice.away.name()],
        (None, None) => ["", ""],
    }
}

/// `None` until the match has started.
fn score(shown: &Shown) -> Option<String> {
    let [home, away] = shown
        .observation
        .score
        .filter(|_| shown.observation.phase != Phase::NotStarted)?;
    Some(format!("{home} – {away}"))
}

/// Penalties tell who won, so a covered result leaves them out.
fn state(shown: &Shown, is_covered: bool) -> Option<String> {
    let seen = &shown.observation;
    let name = match seen.phase {
        Phase::NotStarted => "Not started",
        Phase::FirstHalf => "First half",
        Phase::HalfTime => "Half time",
        Phase::SecondHalf => "Second half",
        Phase::ExtraTime => "Extra time",
        Phase::BreakTime => "Break in extra time",
        Phase::Penalties => "Penalty shoot-out",
        Phase::Playing => "Playing",
        Phase::Interrupted => "Interrupted",
        Phase::Finished => "Finished",
        Phase::AfterExtraTime => "Finished after extra time",
        Phase::AfterPenalties => "Finished after penalties",
        Phase::Awarded => "Awarded",
        Phase::Postponed => "Postponed",
        Phase::Cancelled => "Cancelled",
        Phase::Abandoned => "Abandoned",
        Phase::Unknown => return None,
    };
    let is_running = matches!(
        seen.phase,
        Phase::FirstHalf | Phase::SecondHalf | Phase::ExtraTime | Phase::Playing
    );
    let minute = seen.minute.filter(|_| is_running);
    let minute = minute.map_or(String::new(), |minute| format!("{minute}′ · "));
    let penalties = seen.penalties.filter(|_| !is_covered);
    let penalties = penalties.map_or(String::new(), |[home, away]| {
        format!(" · {home} – {away} on penalties")
    });
    Some(format!("{minute}{name}{penalties}"))
}

fn times(game: &Match, shown: Option<&Shown>) -> String {
    let mut line = format!("Kickoff {}", local_time(game.kickoff, "%H:%M"));
    let seen = shown.map(|shown| shown.times).unwrap_or_default();
    for (word, at) in [("Started", seen.started), ("Ended", seen.ended)] {
        if let Some(at) = at {
            line += &format!(" · {word} about {}", local_time(at, "%H:%M"));
        }
    }
    line
}

fn problem_message(problem: InfoProblem) -> String {
    match problem {
        InfoProblem::NoMatchToday => "These clubs do not play each other today.".into(),
        InfoProblem::Failed(failure) => {
            failure_message(failure, WebSource::Highlightly, "the match")
        }
    }
}

fn note<'a>(message: impl text::IntoFragment<'a>, size: f32) -> Element<'a, Message> {
    text(message).size(size).style(style::muted).into()
}

/// Why a page is empty although its data was not there at once.
fn missing(app: &App, size: f32) -> Element<'_, Message> {
    let message = if app.info.skips_background(Timestamp::now()) {
        "Left out, to keep today’s requests for the match."
    } else if app.info.problem().is_some() {
        "Not available."
    } else {
        "Loading…"
    };
    note(message, size)
}

fn waiting(app: &App, size: f32) -> Element<'_, Message> {
    let message = if app.info.is_holding_back() {
        "Follows after the Info delay."
    } else if app.info.problem().is_some() {
        "Not available."
    } else {
        "Loading…"
    };
    note(message, size)
}

fn lineups(app: &App, size: f32, narrow: bool) -> Element<'_, Message> {
    let Some(lineups) = app.info.lineups() else {
        return note(
            "Not announced yet. Lineups usually appear in the last 40 minutes before kickoff.",
            size,
        );
    };
    let clubs = names(app).into_iter().zip(lineups);
    let clubs = clubs.map(|(club, players)| lineup(club, players, size));
    if narrow {
        Column::with_children(clubs).spacing(16).into()
    } else {
        iced::widget::Row::with_children(clubs).spacing(16).into()
    }
}

fn lineup<'a>(club: &'a str, players: &'a Lineup, size: f32) -> Element<'a, Message> {
    let small = |words| note(words, size * 0.75);
    let formation = players.formation.as_ref();
    let rows = players.rows.iter().map(|row| row.join(", "));
    let rows: Vec<_> = if players.fits_formation() {
        rows.collect()
    } else {
        // The rows cannot be trusted, so show only who plays.
        players.rows.iter().flatten().cloned().collect()
    };
    let substitutes = players.substitutes.join(", ");
    column![
        text(club).size(size).font(style::BOLD),
        formation.map(|formation| small(format!("Starting formation {formation}"))),
    ]
    .extend(rows.into_iter().map(|row| text(row).size(size).into()))
    .push((!substitutes.is_empty()).then(|| small("Substitutes".into())))
    .push(text(substitutes).size(size))
    .spacing(4)
    .width(FillPortion(1))
    .into()
}

fn events(app: &App, size: f32) -> Element<'_, Message> {
    let Some(shown) = app.info.shown() else {
        return waiting(app, size);
    };
    let clubs = names(app);
    let events = shown.observation.events.iter().rev();
    let lines: Vec<_> = events
        .map(|event| (format!("{}′", event.minute), event_text(event, clubs)))
        .collect();
    if lines.is_empty() {
        return note("No events yet.", size);
    }
    pairs(lines, size, 2)
}

fn event_text(event: &Event, clubs: [&str; 2]) -> String {
    let name = match event.kind {
        EventKind::Goal => "Goal",
        EventKind::OwnGoal => "Own goal",
        EventKind::PenaltyGoal => "Goal from a penalty",
        EventKind::MissedPenalty => "Missed penalty",
        EventKind::YellowCard => "Yellow card",
        EventKind::RedCard => "Red card",
        EventKind::Substitution => "Substitution",
        EventKind::GoalConfirmed => "VAR decision, goal stands",
        EventKind::GoalCancelled => "VAR decision, goal cancelled",
        EventKind::GoalCancelledOffside => "VAR decision, goal cancelled for offside",
        EventKind::PenaltyGiven => "VAR decision, penalty given",
        EventKind::PenaltyCancelled => "VAR decision, penalty cancelled",
    };
    let people = match (event.kind, &event.player, &event.other) {
        (EventKind::Substitution, Some(off), Some(on)) => format!(": {on} on for {off}"),
        (EventKind::Goal, Some(player), Some(assist)) => {
            format!(": {player} (assist: {assist})")
        }
        (_, Some(player), _) => format!(": {player}"),
        _ => String::new(),
    };
    format!("{name}, {}{people}", clubs[event.side])
}

/// Rows of a short label and its text. `label` is the label's share of the width, out of 10.
fn pairs<'a>(
    rows: impl IntoIterator<Item = (String, String)>,
    size: f32,
    label: u16,
) -> Element<'a, Message> {
    Column::with_children(rows.into_iter().map(|(name, value)| {
        row![
            text(name)
                .size(size)
                .style(style::muted)
                .width(FillPortion(label)),
            text(value).size(size).width(FillPortion(10 - label)),
        ]
        .spacing(8)
        .into()
    }))
    .spacing(6)
    .into()
}

fn statistics(app: &App, size: f32) -> Element<'_, Message> {
    let Some(shown) = app.info.shown() else {
        return waiting(app, size);
    };
    let values = &shown.observation.statistics;
    if values.is_empty() {
        return note("No statistics yet.", size);
    }
    let line = |name: String, [home, away]: [String; 2], font| {
        row![
            text(name).size(size).width(FillPortion(5)),
            text(home).size(size).font(font).width(FillPortion(3)),
            text(away).size(size).font(font).width(FillPortion(3)),
        ]
        .spacing(8)
        .into()
    };
    let heading = line(String::new(), names(app).map(String::from), style::BOLD);
    let lines = values.iter().map(|(kind, sides)| {
        let sides = sides.map(|value| {
            value.map_or("–".into(), |value| match kind {
                Statistic::Possession => format!("{:.0}%", value * 100.0),
                Statistic::ExpectedGoals => format!("{value:.2}"),
                _ => format!("{value:.0}"),
            })
        });
        line(statistic_name(*kind).into(), sides, style::REGULAR)
    });
    Column::with_children(std::iter::once(heading).chain(lines))
        .spacing(6)
        .into()
}

fn statistic_name(kind: Statistic) -> &'static str {
    match kind {
        Statistic::Possession => "Possession",
        Statistic::ExpectedGoals => "Expected goals",
        Statistic::Shots => "Shots",
        Statistic::ShotsOnTarget => "Shots on target",
        Statistic::BigChances => "Big chances",
        Statistic::Corners => "Corners",
        Statistic::Offsides => "Offsides",
        Statistic::Fouls => "Fouls",
        Statistic::YellowCards => "Yellow cards",
        Statistic::RedCards => "Red cards",
        Statistic::Passes => "Passes",
        Statistic::Saves => "Saves",
    }
}

fn table(app: &App, size: f32) -> Element<'_, Message> {
    let Some(rows) = app.info.table() else {
        return missing(app, size);
    };
    if rows.is_empty() {
        return note("This competition has no table.", size);
    }
    // Only as much as the delay lets the viewer know.
    let is_playing = app
        .info
        .shown()
        .is_some_and(|shown| shown.observation.phase.is_playing());
    let line = |values: [String; 5], font| {
        let shares = [1, 6, 2, 2, 2];
        let values = values.into_iter().zip(shares);
        let values = values.map(|(value, share)| {
            text(value)
                .size(size)
                .font(font)
                .width(FillPortion(share))
                .into()
        });
        iced::widget::Row::with_children(values).spacing(6).into()
    };
    let heading = line(
        ["", "Club", "Played", "GD", "Points"].map(String::from),
        style::REGULAR,
    );
    let rows = rows.iter().map(|row| {
        let font = if row.is_in_match {
            style::BOLD
        } else {
            style::REGULAR
        };
        let playing = if row.is_in_match && is_playing {
            " (playing now)"
        } else {
            ""
        };
        let difference = match row.goal_difference {
            0 => "0".into(),
            difference => format!("{difference:+}").replace('-', "−"),
        };
        let values = [
            row.position.to_string(),
            format!("{}{playing}", row.club),
            row.played.to_string(),
            difference,
            row.points.to_string(),
        ];
        line(values, font)
    });
    Column::with_children(std::iter::once(heading).chain(rows))
        .spacing(6)
        .into()
}

fn form(app: &App, size: f32) -> Element<'_, Message> {
    let results = names(app).into_iter().enumerate();
    let results = results.filter_map(|(side, club)| {
        let results = app.info.last_five(side)?.iter().map(|result| match result {
            GameResult::Won => "Won",
            GameResult::Drawn => "Drawn",
            GameResult::Lost => "Lost",
        });
        let results = results.collect::<Vec<_>>().join(", ");
        Some((format!("{club}, last five"), results))
    });
    let games = app.info.meetings().unwrap_or_default().iter().map(|game| {
        let [home, away] = game.score;
        (
            local_time(game.kickoff, "%-d %b %Y"),
            format!("{} {home} – {away} {}", game.home, game.away),
        )
    });
    let lines: Vec<_> = results.chain(games).collect();
    if lines.is_empty() {
        return missing(app, size);
    }
    pairs(lines, size, 4)
}

fn details(app: &App, size: f32) -> Element<'_, Message> {
    let Some(details) = app.info.details() else {
        return missing(app, size);
    };
    let mut competition = competition_name(details.competition).to_owned();
    if let Some(round) = &details.round {
        competition += &format!(", {round}");
    }
    let others = [
        ("Venue", &details.venue),
        ("Referee", &details.referee),
        ("Weather", &details.weather),
    ];
    let others = others
        .into_iter()
        .filter_map(|(name, value)| Some((name.to_owned(), value.clone()?)));
    let first = ("Competition".to_owned(), competition);
    pairs(std::iter::once(first).chain(others), size, 3)
}

fn live_text(app: &App, size: f32) -> Element<'_, Message> {
    let small = size * 0.75;
    let live = &app.live;
    let problem = live.problem().map(|failure| {
        let message = failure_message(failure, WebSource::Guardian, "live text");
        problem_line(message, Message::TryLiveTextAgain, small)
    });
    let Some(blog) = live.blog() else {
        let state = if live.is_holding_back() {
            "Follows after the Info delay."
        } else if live.has_no_blog() {
            "The Guardian has no live blog about this match yet."
        } else if live.problem().is_some() {
            ""
        } else {
            "Looks for a live blog from two hours before kickoff."
        };
        return column![problem, note(state, size)].spacing(8).into();
    };
    let logo = style::guardian_logo(app.display.mode);
    let credits = column![
        text(&blog.headline).size(size).font(style::BOLD),
        blog.byline.as_ref().map(|byline| note(byline, small)),
        button(text("Read on the Guardian").size(small))
            .padding([3, 10])
            .style(style::outlined(false))
            .on_press_with(|| Message::OpenLink(blog.link.clone())),
    ]
    .spacing(4)
    .width(Fill);
    let posts = live.posts().iter().map(|post| self::post(post, blog, size));
    column![
        problem,
        row![credits, logo].spacing(8),
        Column::with_children(posts).spacing(16),
        note(&blog.copyright, small),
    ]
    .spacing(12)
    .into()
}

fn post<'a>(post: &'a Post, blog: &'a Blog, size: f32) -> Element<'a, Message> {
    let time = local_time(post.published, "%H:%M");
    let time = if post.is_key_event {
        format!("{time} · Key event")
    } else {
        time
    };
    let blocks = post.blocks.iter().map(|block| {
        let is_heading = block.kind == BlockKind::Heading;
        let spans: Vec<_> = block
            .spans
            .iter()
            .map(|words| {
                let font = iced::Font {
                    weight: if words.is_bold || is_heading {
                        iced::font::Weight::Bold
                    } else {
                        iced::font::Weight::Normal
                    },
                    style: if words.is_italic {
                        iced::font::Style::Italic
                    } else {
                        iced::font::Style::Normal
                    },
                    ..style::REGULAR
                };
                span(&*words.text)
                    .font(font)
                    .underline(words.link.is_some())
                    .link_maybe(words.link.clone())
            })
            .collect();
        let words = rich_text(spans).size(size).on_link_click(Message::OpenLink);
        match block.kind {
            BlockKind::ListItem => row![text("•").size(size), words].spacing(8).into(),
            BlockKind::Quote => container(words).padding(padding::left(16)).into(),
            BlockKind::Paragraph | BlockKind::Heading => words.into(),
        }
    });
    let partial = post.is_partial.then(|| {
        row![
            text("Part of this post cannot be shown here.")
                .size(size * 0.75)
                .style(style::muted),
            button(text("See it on the Guardian").size(12))
                .padding([2, 8])
                .style(style::outlined(false))
                .on_press_with(|| Message::OpenLink(blog.link.clone())),
        ]
        .spacing(8)
        .align_y(Alignment::Center)
    });
    column![
        note(time, size * 0.75),
        post.title
            .as_ref()
            .map(|title| text(title).size(size).font(style::BOLD)),
        Column::with_children(blocks).spacing(8),
        partial,
    ]
    .spacing(4)
    .into()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::match_info::{Observation, Times};

    #[test]
    fn a_covered_result_does_not_show_the_penalties() {
        let shown = Shown {
            observation: Observation {
                phase: Phase::AfterPenalties,
                minute: None,
                score: Some([1, 1]),
                penalties: Some([4, 3]),
                events: Vec::new(),
                statistics: Vec::new(),
            },
            times: Times::default(),
            at: 0,
        };
        let words = |is_covered| state(&shown, is_covered).unwrap();
        assert_eq!(words(true), "Finished after penalties");
        assert_eq!(
            words(false),
            "Finished after penalties · 4 – 3 on penalties"
        );
    }

    #[test]
    fn the_one_who_comes_on_is_named_first() {
        let event = |kind| Event {
            minute: "67".into(),
            side: 1,
            kind,
            player: Some("Marlow".into()),
            other: Some("Pike".into()),
        };
        let words = |kind| event_text(&event(kind), ["Arsenal", "Everton"]);
        assert_eq!(
            words(EventKind::Substitution),
            "Substitution, Everton: Pike on for Marlow"
        );
        assert_eq!(
            words(EventKind::Goal),
            "Goal, Everton: Marlow (assist: Pike)"
        );
    }
}
