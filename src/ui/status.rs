//! The Status screen: Overall and Problems.

use std::time::Duration;

use iced::widget::{Column, Row, button, column, container, row, scrollable, text};
use iced::{Alignment, Element, Fill, FillPortion};
use objc2::runtime::AnyObject;
use objc2::{class, msg_send};

use super::shell::{self, session_state};
use super::{App, KoreanMode, Message, StatusPage, Topic, elapsed, style};
use crate::domain::session::Failure;
use crate::domain::status::{Kind, Problem, RequestFailure};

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
            text("No match chosen").style(style::muted),
            text(app.settings.audio_source.to_string()),
        ]
        .spacing(6),
    )
}

/// Nothing asks the web for anything yet.
fn web_requests(app: &App) -> container::Container<'static, Message> {
    style::card(
        helped(app, "Web requests", Topic::WebRequests),
        column![
            style::pair("Highlightly", value(NOTHING)),
            style::pair("Guardian", value(NOTHING)),
            style::pair("Wikipedia", value(NOTHING)),
        ]
        .spacing(6),
    )
}

/// What to show for the two features that have no measurements yet.
fn unmeasured(app: &App) -> [(&'static str, &'static str); 2] {
    let state = |on| if on { NOTHING } else { "Off" };
    [
        ("Name checking", state(app.name_checking)),
        ("Korean translation", state(app.korean != KoreanMode::Off)),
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
    let responses = &app.status.transcription;
    let now = app.status.now();
    let average = |minutes| seconds(responses.average(now, MINUTE * minutes));
    let times = [
        seconds(responses.latest()),
        average(1),
        average(3),
        average(15),
    ];
    let others = unmeasured(app).map(|(name, state)| line(name, [state; 4].map(String::from)));
    style::card(
        helped(app, "Response time", Topic::ResponseTime),
        column![
            line("", ["Latest", "1 min", "3 min", "15 min"].map(String::from)),
            line("Transcription", times),
        ]
        .extend(others)
        .spacing(6),
    )
}

fn seconds(time: Option<Duration>) -> String {
    time.map_or(NOTHING.into(), |time| {
        format!("{:.2} s", time.as_secs_f32())
    })
}

fn speed(app: &App) -> container::Container<'static, Message> {
    let speed = app.status.transcription.speed(app.status.now(), MINUTE);
    let speed = speed.map_or(NOTHING.into(), |speed| format!("{speed:.0}× real"));
    let others = unmeasured(app).map(|(name, state)| style::pair(name, value(state)));
    style::card(
        helped(app, "Speed, last 1 min", Topic::Speed),
        column![style::pair("Transcription", text(speed))]
            .extend(others)
            .spacing(6),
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

fn problem_page(app: &App) -> Element<'_, Message> {
    let problems = &app.status.problems;
    let offset = utc_offset();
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
                    text(time_of_day(problem.at, offset))
                        .style(style::muted)
                        .width(80),
                    text(source(problem.problem)).width(160),
                    text(format!("{}{times}", message(problem.problem))).width(Fill),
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

fn source(problem: Problem) -> &'static str {
    match problem {
        Problem::AudioGap(_) => "Audio source",
        Problem::NotTranscribed(_) | Problem::TranscriptionFailed(_) => "Transcription",
    }
}

fn message(problem: Problem) -> String {
    match problem {
        Problem::AudioGap(time) => format!("Gap of {:.1} s.", time.as_secs_f32()),
        Problem::NotTranscribed(time) => {
            format!("{:.1} s of audio was missed.", time.as_secs_f32())
        }
        Problem::TranscriptionFailed(failure) => match failure {
            RequestFailure::Unreachable => "oMLX is not running.",
            RequestFailure::KeyRefused => "oMLX did not accept the key.",
            RequestFailure::ModelMissing => "oMLX does not have the model.",
            RequestFailure::TimedOut => "No reply in time.",
            RequestFailure::Suppressed => "The reply was too long to be speech.",
            RequestFailure::Unusable => "No usable reply.",
        }
        .to_owned(),
    }
}

/// Seconds to add to UTC for the time on this Mac.
fn utc_offset() -> i64 {
    // SAFETY: both methods take no arguments. The first returns an object that lives as long as
    // the current autorelease pool, and it is used only here. The second returns an `NSInteger`.
    let offset: isize = unsafe {
        let zone: *mut AnyObject = msg_send![class!(NSTimeZone), localTimeZone];
        msg_send![zone, secondsFromGMT]
    };
    offset as i64
}

fn time_of_day(at: u64, offset: i64) -> String {
    let seconds = (at as i64 + offset).rem_euclid(24 * 60 * 60);
    let (hours, minutes) = (seconds / 3600, seconds / 60 % 60);
    format!("{hours:02}:{minutes:02}:{:02}", seconds % 60)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn times_follow_the_time_zone() {
        assert_eq!(time_of_day(0, 9 * 3600), "09:00:00");
        assert_eq!(time_of_day(3599, -3600), "23:59:59");
        assert!(utc_offset().abs() <= 14 * 3600);
    }
}
