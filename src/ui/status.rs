//! The Status screen: Overall and Problems.

use std::time::Duration;

use iced::widget::{Column, Id, Row, button, column, container, row, scrollable, text};
use iced::{Alignment, Element, Fill, FillPortion};

use super::shell::{self, session_state};
use super::{App, Message, StatusPage, Topic, elapsed, style};
use crate::app::settings::KoreanMode;
use crate::domain::session::Failure;
use crate::domain::status::{Kind, Problem, RequestFailure, Responses};
use crate::domain::web::{WebFailure, WebSource};

/// Fits a title and three lines. Side-by-side cards need a height to be equally tall.
const PAIR_HEIGHT: f32 = 140.0;
const MINUTE: Duration = Duration::from_secs(60);
/// Shown where nothing was measured.
const NOTHING: &str = "–";

const COUNTS: [(Kind, &str); 4] = [
    (Kind::Failed, "Failed"),
    (Kind::MissedAudio, "Missed audio"),
    (Kind::NotChecked, "Not checked"),
    (Kind::NoKorean, "No Korean"),
];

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
        .as_ref()
        .map(|session| format!(" · {}", elapsed(session.elapsed)));
    style::card(
        title("Session"),
        column![
            text(format!(
                "{}{}",
                session_state(app),
                time.unwrap_or_default()
            )),
            match_name(app),
            text(app.settings.audio_source.to_string()),
        ]
        .spacing(6),
    )
}

fn match_name(app: &App) -> Element<'static, Message> {
    let chosen = || app.matches.choice.as_ref().map(|choice| choice.name());
    let name = match &app.session {
        Some(session) => session.match_name.clone(),
        None => chosen(),
    };
    name.map_or_else(
        || text("No match chosen").style(style::muted).into(),
        |name| text(name).into(),
    )
}

/// Only sources that were asked since launch have a value.
fn web_requests(app: &App) -> container::Container<'static, Message> {
    style::card(
        helped(app, "Web requests", Topic::WebRequests),
        column![
            style::pair("Highlightly", text(quota(app, WebSource::Highlightly))),
            style::pair("Guardian", text(quota(app, WebSource::Guardian))),
            style::pair("Wikipedia", value(NOTHING)),
        ]
        .spacing(6),
    )
}

fn quota(app: &App, source: WebSource) -> String {
    app.status
        .quota(source)
        .map_or(NOTHING.into(), |(at, quota)| {
            let at = super::local_time(at as i64, "%H:%M");
            format!("{} of {} at {at}", quota.used, quota.limit)
        })
}

/// The features that a model works for, and what was measured. `Err` holds what to show instead.
fn features(app: &App) -> [(&'static str, Result<&Responses, &'static str>); 3] {
    let translates = app.settings.korean_translation != KoreanMode::Off;
    [
        ("Transcription", Ok(&app.status.transcription)),
        (
            "Name checking",
            app.checks_names().then_some(&app.status.names).ok_or("Off"),
        ),
        (
            "Korean translation",
            translates.then_some(&app.status.translation).ok_or("Off"),
        ),
    ]
}

fn response_time(app: &App) -> container::Container<'static, Message> {
    let line = |name, values: [String; 4]| {
        row![text(name).width(FillPortion(2))]
            .extend(values.map(|value| {
                text(value)
                    .width(FillPortion(1))
                    .align_x(iced::Right)
                    .into()
            }))
            .into()
    };
    let now = app.status.now();
    let lines = features(app).map(|(name, responses)| {
        let times = match responses {
            Ok(responses) => {
                let average = |minutes| seconds(responses.average(now, MINUTE * minutes));
                [
                    seconds(responses.latest()),
                    average(1),
                    average(3),
                    average(15),
                ]
            }
            Err(state) => [state; 4].map(String::from),
        };
        line(name, times)
    });
    style::card(
        helped(app, "Response time", Topic::ResponseTime),
        column![line(
            "",
            ["Latest", "1 min", "3 min", "15 min"].map(String::from)
        )]
        .extend(lines)
        .spacing(6),
    )
}

fn seconds(time: Option<Duration>) -> String {
    time.map_or(NOTHING.into(), |time| {
        format!("{:.2} s", time.as_secs_f32())
    })
}

fn speed(app: &App) -> container::Container<'static, Message> {
    let lines = features(app).map(|(name, responses)| {
        let unit = match name {
            "Transcription" => "× real",
            _ => " tok/s",
        };
        let speed = responses.map(|responses| responses.speed(app.status.now(), MINUTE));
        let speed = match speed {
            Ok(Some(speed)) => format!("{speed:.0}{unit}"),
            Ok(None) => NOTHING.into(),
            Err(state) => state.into(),
        };
        style::pair(name, text(speed))
    });
    style::card(
        helped(app, "Speed, last 1 min", Topic::Speed),
        Column::with_children(lines).spacing(6),
    )
}

pub fn service_state(app: &App) -> String {
    match &app.service {
        None => "Checking…".to_owned(),
        Some(Ok(service)) => format!("Ready · {}", service.version),
        Some(Err(Failure::ServiceUnreachable)) => "Not running".to_owned(),
        Some(Err(Failure::KeyRefused)) => "Key not accepted".to_owned(),
        Some(Err(_)) => "Not answering".to_owned(),
    }
}

fn omlx(app: &App) -> container::Container<'static, Message> {
    let service = app
        .service
        .as_ref()
        .and_then(|service| service.as_ref().ok());
    let loaded = service.map_or(NOTHING.into(), |service| service.models_loaded.to_string());
    let memory = service.map_or(NOTHING.into(), |service| {
        let gigabytes = |bytes: u64| bytes / 1_000_000_000;
        let used = gigabytes(service.memory_used);
        match service.memory_max {
            Some(max) => format!("{used} of {} GB", gigabytes(max)),
            None => format!("{used} GB"),
        }
    });
    style::card(
        helped(app, "oMLX", Topic::Omlx),
        column![
            style::pair(
                text(service_state(app)),
                button("Check again")
                    .padding([2, 10])
                    .style(style::outlined(false))
                    .on_press(Message::CheckService)
            ),
            style::pair("Models loaded", text(loaded)),
            style::pair("Memory", text(memory)),
        ]
        .spacing(6),
    )
}

fn problem_counts(app: &App) -> container::Container<'static, Message> {
    let counts = COUNTS.map(|(kind, name)| {
        text(format!("{name} {}", app.status.problems.count(kind)))
            .width(FillPortion(1))
            .into()
    });
    style::card(
        helped(app, "Problems, last 15 min", Topic::Problems),
        Row::with_children(counts),
    )
}

pub const PROBLEMS_ID: Id = Id::new("problems");

pub fn problem_id(number: u64) -> Id {
    Id::from(format!("problem-{number}"))
}

fn problem_page(app: &App) -> Element<'_, Message> {
    let problems = &app.status.problems;
    let list: Element<'_, Message> = if problems.list.is_empty() {
        let since = if problems.cleared {
            "No problems since you cleared the list"
        } else {
            "No problems since the app opened"
        };
        text(since).style(style::muted).into()
    } else {
        scrollable(
            Column::with_children(problems.list.iter().enumerate().map(|(index, problem)| {
                let times = if problem.times > 1 {
                    format!(" ×{}", problem.times)
                } else {
                    String::new()
                };
                let line = row![
                    text(time_of_day(problem.at)).style(style::muted).width(80),
                    text(source(problem.problem)).width(160),
                    text(format!("{}{times}", message(problem.problem))).width(Fill),
                ];
                container(line)
                    .id(problem_id(problems.number(index)))
                    .into()
            }))
            .spacing(8)
            .padding(iced::padding::right(16)),
        )
        .id(PROBLEMS_ID)
        .on_scroll(|view| Message::ProblemsScrolled(view.absolute_offset().y))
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

fn source(problem: Problem) -> &'static str {
    match problem {
        Problem::AudioGap(_) => "Audio source",
        Problem::NotTranscribed(_) | Problem::TranscriptionFailed(_) => "Transcription",
        Problem::NameCheckingNotReady(_)
        | Problem::NameCheckFailed(_)
        | Problem::NameChecksBehind => "Name checking",
        Problem::TranslationNotReady(_)
        | Problem::TranslationFailed(_)
        | Problem::TranslationRejected
        | Problem::TranslationsBehind
        | Problem::TranslationUnchecked => "Korean translation",
        Problem::WebFailed(source, _) => source.name(),
    }
}

fn message(problem: Problem) -> String {
    match problem {
        Problem::AudioGap(time) => format!("Gap of {:.1} s.", time.as_secs_f32()),
        Problem::NotTranscribed(time) => {
            format!("{:.1} s of audio was missed.", time.as_secs_f32())
        }
        Problem::NameCheckingNotReady(RequestFailure::TimedOut)
        | Problem::TranslationNotReady(RequestFailure::TimedOut) => {
            "The model did not load in time.".into()
        }
        Problem::NameChecksBehind => "Checks took too long, so a caption was skipped.".into(),
        Problem::TranslationRejected => {
            "The Korean had foreign words or a wrong name, so it is not shown.".into()
        }
        Problem::TranslationsBehind => {
            "Translations took too long, so a caption was skipped.".into()
        }
        Problem::TranslationUnchecked => {
            "The names were not checked, so a caption was not translated.".into()
        }
        Problem::TranscriptionFailed(RequestFailure::Suppressed) => {
            "The reply was too long to be speech.".into()
        }
        Problem::TranscriptionFailed(failure)
        | Problem::NameCheckingNotReady(failure)
        | Problem::NameCheckFailed(failure)
        | Problem::TranslationNotReady(failure)
        | Problem::TranslationFailed(failure) => match failure {
            RequestFailure::Unreachable => "oMLX is not running.",
            RequestFailure::KeyRefused => "oMLX did not accept the key.",
            RequestFailure::ModelMissing => "oMLX does not have the model.",
            RequestFailure::TimedOut => "No reply in time.",
            RequestFailure::Suppressed => "The reply was too long.",
            RequestFailure::Unusable => "No usable reply.",
        }
        .to_owned(),
        Problem::WebFailed(source, failure) => match failure {
            WebFailure::NotConfigured if source == WebSource::Wikipedia => {
                "The config file has no usable contact."
            }
            WebFailure::NotConfigured => "There is no key.",
            WebFailure::Busy => "Too many requests. It asked us to wait.",
            WebFailure::KeyRefused => "The key was not accepted.",
            WebFailure::QuotaUsedUp => "Today’s requests are used up.",
            WebFailure::Unreachable => "Could not be reached.",
            WebFailure::TimedOut => "No reply in time.",
            WebFailure::Unusable => "No usable reply.",
        }
        .to_owned(),
    }
}

/// The time on this Mac.
fn time_of_day(at: u64) -> String {
    super::local_time(at as i64, "%H:%M:%S")
}
