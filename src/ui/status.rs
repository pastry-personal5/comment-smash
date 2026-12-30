//! The Status screen: Overall and Problems.

use iced::widget::{Column, Row, button, column, container, row, scrollable, text};
use iced::{Alignment, Element, Fill, FillPortion};

use super::problems::Kind;
use super::shell::{self, session_state};
use super::{App, KoreanMode, Message, StatusPage, Topic, elapsed, sample, style};

/// Fits a title and three lines. Side-by-side cards need a height to be equally tall.
const PAIR_HEIGHT: f32 = 140.0;

pub fn view(app: &App) -> Element<'_, Message> {
    let item = |page, icon, name| {
        button(
            row![style::icon(icon, app.display), text(name)]
                .spacing(8)
                .align_y(Alignment::Center),
        )
        .width(Fill)
        .padding([8, 10])
        .style(style::choice(app.status_page == page))
        .on_press(Message::ShowStatus(page))
    };
    let sidebar = column![
        item(StatusPage::Overall, style::Icon::Overall, "Overall"),
        item(StatusPage::Problems, style::Icon::Problems, "Problems"),
    ]
    .spacing(4)
    .padding(8)
    .width(160);
    let page = match app.status_page {
        StatusPage::Overall => overall(app),
        StatusPage::Problems => problem_page(app),
    };
    row![container(sidebar).height(Fill).style(style::surface), page].into()
}

fn overall(app: &App) -> Element<'_, Message> {
    let two = |left: container::Container<'static, Message>,
               right: container::Container<'static, Message>| {
        row![left.height(Fill), right.height(Fill)]
            .spacing(12)
            .height(PAIR_HEIGHT)
    };
    scrollable(
        column![
            two(session(app), web_requests(app)),
            response_time(app),
            two(speed(app), omlx(app)),
            problem_counts(app),
        ]
        .spacing(12)
        .padding(16),
    )
    .width(Fill)
    .height(Fill)
    .into()
}

fn title(name: &'static str) -> Element<'static, Message> {
    text(name).size(15).font(style::BOLD).into()
}

fn helped(app: &App, name: &'static str, topic: Topic) -> Element<'static, Message> {
    shell::with_help(title(name), topic, app.display)
}

fn value(value: &'static str) -> Element<'static, Message> {
    text(value).into()
}

fn session(app: &App) -> container::Container<'static, Message> {
    let time = app
        .session
        .map(|session| format!(" · {}", elapsed(session.elapsed)));
    style::card(
        title("Session"),
        column![
            text(format!(
                "{}{}",
                session_state(app),
                time.unwrap_or_default()
            )),
            text(sample::CLUBS),
            text(app.audio_source.to_string()),
        ]
        .spacing(6),
    )
}

fn web_requests(app: &App) -> container::Container<'static, Message> {
    let used = |on: &'static str| if app.match_info { on } else { "–" };
    style::card(
        helped(app, "Web requests", Topic::WebRequests),
        column![
            style::pair("Highlightly", value(used("37 of 100 at 16:24"))),
            style::pair("Guardian", value(used("120 of 500 at 16:24"))),
            style::pair("Wikipedia", value("3 this run")),
        ]
        .spacing(6),
    )
}

/// The three models, and what to show in place of a measurement, if anything.
fn models(app: &App) -> [(&'static str, Option<&'static str>); 3] {
    let state = |on: bool| match app.session {
        _ if !on => Some("Off"),
        None => Some("–"),
        Some(_) => None,
    };
    [
        ("Transcription", state(true)),
        ("Name checking", state(app.name_checking)),
        ("Korean translation", state(app.korean != KoreanMode::Off)),
    ]
}

fn response_time(app: &App) -> container::Container<'static, Message> {
    let line = |name, values: [&'static str; 4]| {
        row![text(name).width(FillPortion(2))]
            .extend(values.map(|value| {
                text(value)
                    .width(FillPortion(1))
                    .align_x(iced::Right)
                    .into()
            }))
            .into()
    };
    let rows = models(app)
        .into_iter()
        .zip(sample::RESPONSE_TIMES)
        .map(|((name, instead), times)| line(name, instead.map_or(times, |instead| [instead; 4])));
    style::card(
        helped(app, "Response time", Topic::ResponseTime),
        Column::with_children(
            std::iter::once(line("", ["Latest", "1 min", "3 min", "15 min"])).chain(rows),
        )
        .spacing(6),
    )
}

fn speed(app: &App) -> container::Container<'static, Message> {
    let rows = models(app)
        .into_iter()
        .zip(sample::SPEEDS)
        .map(|((name, instead), speed)| style::pair(name, value(instead.unwrap_or(speed))));
    style::card(
        helped(app, "Speed, last 1 min", Topic::Speed),
        Column::with_children(rows).spacing(6),
    )
}

fn omlx(app: &App) -> container::Container<'static, Message> {
    style::card(
        helped(app, "oMLX", Topic::Omlx),
        column![
            style::pair(
                "Ready · 0.8.9",
                // Nothing to check until the app connects to oMLX.
                button("Check again")
                    .padding([2, 10])
                    .style(style::outlined(false))
            ),
            style::pair("Models loaded", value("3")),
            style::pair("Memory", value("21 of 96 GB")),
        ]
        .spacing(6),
    )
}

fn problem_counts(app: &App) -> container::Container<'static, Message> {
    let counts = Kind::ALL.map(|(kind, name)| {
        text(format!("{name} {}", app.problems.count(kind)))
            .width(FillPortion(1))
            .into()
    });
    style::card(
        helped(app, "Problems, last 15 min", Topic::Problems),
        Row::with_children(counts),
    )
}

fn problem_page(app: &App) -> Element<'_, Message> {
    let problems = &app.problems;
    let list: Element<'_, Message> = if problems.list.is_empty() {
        let since = if problems.cleared {
            "No problems since you cleared the list"
        } else {
            "No problems since the app opened"
        };
        text(since).style(style::muted).into()
    } else {
        scrollable(
            Column::with_children(problems.list.iter().map(|problem| {
                let times = if problem.times > 1 {
                    format!(" ×{}", problem.times)
                } else {
                    String::new()
                };
                row![
                    text(format!(
                        "{:02}:{:02}:{:02}",
                        problem.at / 3600,
                        problem.at / 60 % 60,
                        problem.at % 60
                    ))
                    .style(style::muted)
                    .width(80),
                    text(problem.source).width(160),
                    text(format!("{}{times}", problem.message)).width(Fill),
                ]
                .into()
            }))
            .spacing(8)
            .padding(iced::padding::right(16)),
        )
        .height(Fill)
        .into()
    };
    let heading = style::pair(
        helped(app, "Problem list", Topic::ProblemList),
        button("Clear")
            .padding([3, 12])
            .style(style::outlined(false))
            .on_press_maybe((!problems.list.is_empty()).then_some(Message::ClearProblems)),
    );
    column![
        problem_counts(app),
        style::card(heading, container(list).height(Fill)).height(Fill)
    ]
    .spacing(12)
    .padding(16)
    .into()
}
