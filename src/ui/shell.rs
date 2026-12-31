//! The main window: sidebar, toolbar, dialogs and help messages.

use iced::theme::Mode;
use iced::widget::{
    Column, Row, Space, button, center, checkbox, column, container, mouse_area, opaque, pick_list,
    pin, row, stack, text, toggler,
};
use iced::{Alignment, Color, Element, Fill, FillPortion, Point, Rectangle, Size, mouse, padding};

use super::style::Display;
use super::workspace::{Layout, Panel};
use super::{
    App, AudioSource, CAPTION_SIZES, Delay, KoreanMode, LAYOUT_ID, Message, Popup, Screen,
    SettingsPage, Topic, elapsed, help_id, panels, status, style,
};
use crate::domain::session::{Failure, Outcome, State};

const HELP_WIDTH: f32 = 320.0;
const LAYOUTS_WIDTH: f32 = 180.0;
const FIXED: &str = "Can change after Stop.";

pub fn view(app: &App) -> Element<'_, Message> {
    let screen = match app.screen {
        Screen::Transcribe => column![toolbar(app), message_bar(app), panels::grid(app)].into(),
        Screen::Status => status::view(app),
        Screen::Settings => settings(app),
    };
    let mut layers = stack![row![
        sidebar(app),
        container(screen).width(Fill).height(Fill)
    ]];
    if let Some(drag) = app.drag.filter(|drag| drag.is_moving()) {
        // `pin` squeezes content near the right and bottom edges, so stop short of them.
        let at = Point::new(
            (drag.pointer.x - 20.0).clamp(0.0, app.main_size.width - 180.0),
            (drag.pointer.y - 16.0).clamp(0.0, app.main_size.height - 40.0),
        );
        layers = layers.push(
            mouse_area(
                container(pin(panels::dragged(drag.panel)).position(at))
                    .width(Fill)
                    .height(Fill),
            )
            .interaction(mouse::Interaction::Grabbing),
        );
    }
    if app.more_open {
        layers = layers.push(dialog(more(app), Message::More(false)));
    }
    if let Some(popup) = app.popup {
        layers = layers.push(popup_view(app, popup));
    }
    if app.quit_asked {
        layers = layers.push(dialog(quit(app), Message::CancelQuit));
    }
    layers.into()
}

fn sidebar(app: &App) -> Element<'_, Message> {
    let item = |screen, name: &'static str, count: u32| {
        let count = (count > 0).then(|| text(count).size(12).font(style::BOLD));
        button(row![text(name).width(Fill), count].align_y(Alignment::Center))
            .width(Fill)
            .padding([8, 12])
            .style(style::choice(app.screen == screen))
            .on_press(Message::Show(screen))
    };
    container(
        column![
            item(Screen::Transcribe, "Transcribe", 0),
            item(Screen::Status, "Status", app.status.problems.new),
            Space::new().height(Fill),
            item(Screen::Settings, "Settings", 0),
        ]
        .spacing(4),
    )
    .padding(8)
    .width(150)
    .height(Fill)
    .style(style::surface)
    .into()
}

pub fn session_state(app: &App) -> &'static str {
    match app.session.as_ref().map(|session| session.snapshot.state) {
        None => "Ready",
        Some(State::Starting) => "Starting",
        Some(State::Listening) => "Listening",
        Some(State::Finishing) => "Finishing",
        Some(State::Ended(Outcome::Interrupted(_))) => "Interrupted",
        Some(State::Ended(_)) => "Stopped",
    }
}

/// What went wrong with the last session, under the toolbar.
fn message_bar(app: &App) -> Option<Element<'_, Message>> {
    let session = app.session.as_ref()?;
    let State::Ended(outcome) = session.snapshot.state else {
        return None;
    };
    let message = match outcome {
        Outcome::Stopped | Outcome::Cancelled => return None,
        Outcome::Incomplete => "The last few seconds could not be captioned.".to_owned(),
        // Without a time, the session never started listening.
        Outcome::Interrupted(failure) if session.listening_since.is_none() => {
            reason(failure).to_owned()
        }
        Outcome::Interrupted(failure) => {
            format!(
                "Stopped at {}. {}",
                elapsed(session.elapsed),
                reason(failure)
            )
        }
    };
    let bar = container(text(message))
        .padding([8, 12])
        .width(Fill)
        .style(style::boxed);
    Some(container(bar).padding(padding::horizontal(10)).into())
}

fn reason(failure: Failure) -> &'static str {
    match failure {
        Failure::AudioPermission => {
            "macOS does not allow this app to use the audio source. Allow it in System Settings → Privacy & Security, then press Start."
        }
        Failure::NoAudioDevice => {
            "No audio device was found. Choose one in System Settings → Sound, then press Start."
        }
        Failure::DeviceNotOutputOnly => {
            "System audio cannot be read from a device that also has a microphone. Choose the Mac speakers in System Settings → Sound → Output, then press Start."
        }
        Failure::AudioFormat => {
            "The audio device uses a format this app cannot read. Choose another in System Settings → Sound, then press Start."
        }
        Failure::AudioLost => "The audio source stopped. Check it, then press Start.",
        Failure::ServiceUnreachable => {
            "oMLX is not running on this Mac. Open it, then press Start."
        }
        Failure::KeyRefused => {
            "oMLX did not accept the key. Check the key in config/global_config.yaml, then open the app again."
        }
        Failure::ModelMissing => {
            "oMLX does not have the transcription model cohere-transcribe-2.0-bf16. Add it there, then press Start."
        }
        Failure::RecognitionFailing => "Transcription kept failing. Check oMLX, then press Start.",
    }
}

fn toolbar(app: &App) -> Element<'_, Message> {
    let running = app.is_running();
    // Disabled while the last captions arrive.
    let can_press = app
        .session
        .as_ref()
        .is_none_or(|session| !session.is_running() || session.stop.is_some());
    let start = button(text(if running { "Stop" } else { "Start" }).center())
        .width(70)
        .style(if running {
            button::danger
        } else {
            button::primary
        })
        .on_press_maybe(can_press.then_some(Message::StartOrStop));
    let time = app
        .session
        .as_ref()
        .filter(|session| session.listening_since.is_some())
        .map(|session| elapsed(session.elapsed));
    let state = row![
        text("●").size(10).style(move |theme: &iced::Theme| {
            if running {
                text::success(theme)
            } else {
                style::muted(theme)
            }
        }),
        text(session_state(app)),
        time.map(text),
    ]
    .spacing(6)
    .align_y(Alignment::Center)
    .width(150);
    let source: Element<'_, Message> = if running {
        fixed(app.audio_source)
    } else {
        pick_list(
            [AudioSource::SystemAudio, AudioSource::Microphone],
            Some(app.audio_source),
            Message::AudioSource,
        )
        .into()
    };
    let shown = |panel, name| {
        button(name)
            .style(style::outlined(app.workspace.is_visible(panel)))
            .on_press(Message::Toggle(panel))
    };
    let bar = row![
        start,
        state,
        source,
        // Opens Match setup, once that exists.
        button("Choose match").style(style::outlined(false)),
        running.then(|| text(FIXED).size(12).style(style::muted)),
        Space::new().width(Fill),
        shown(Panel::English, "English"),
        shown(Panel::Corrected, "Corrected"),
        shown(Panel::Korean, "Korean"),
        shown(Panel::Info, "Info"),
        container(
            button("Layout")
                .style(style::outlined(false))
                .on_press(Message::OpenLayouts)
        )
        .id(LAYOUT_ID),
        button("⋯")
            .style(style::outlined(false))
            .on_press(Message::More(true)),
    ]
    .spacing(8)
    .align_y(Alignment::Center);
    container(bar).padding([8, 10]).width(Fill).into()
}

/// A setting that cannot change during a session.
fn fixed<'a>(value: impl ToString) -> Element<'a, Message> {
    button(text(value.to_string()))
        .style(style::outlined(false))
        .into()
}

fn dialog<'a>(content: Element<'a, Message>, close: Message) -> Element<'a, Message> {
    let content = container(content)
        .padding(20)
        .width(460)
        .style(style::boxed);
    opaque(mouse_area(center(opaque(content)).style(style::backdrop)).on_press(close))
}

fn more(app: &App) -> Element<'_, Message> {
    let running = app.is_running();
    let help = |name, topic| with_help(text(name).into(), topic, app.display);
    let korean: Element<'_, Message> = if running {
        fixed(app.korean)
    } else {
        // After correction needs Name checking, and a pick list cannot dim one choice.
        let modes = [
            KoreanMode::Off,
            KoreanMode::FromTranscription,
            KoreanMode::AfterCorrection,
        ];
        let modes = &modes[..if app.name_checking { 3 } else { 2 }];
        pick_list(modes.to_vec(), Some(app.korean), Message::Korean).into()
    };
    let sizes: Vec<u32> = CAPTION_SIZES.step_by(2).collect();
    column![
        text("More").size(17).font(style::BOLD),
        style::pair(
            help("Name checking", Topic::NameChecking),
            toggler(app.name_checking).on_toggle_maybe((!running).then_some(Message::NameChecking))
        ),
        style::pair(help("Korean translation", Topic::KoreanTranslation), korean),
        running.then(|| {
            text("Name checking and Korean translation can change after Stop.")
                .size(12)
                .style(style::muted)
        }),
        style::pair(
            help("Match info", Topic::MatchInfo),
            toggler(app.match_info).on_toggle(Message::MatchInfo)
        ),
        style::pair(
            help("Info delay", Topic::InfoDelay),
            pick_list(Delay::ALL, Some(app.delay), Message::Delay)
        ),
        style::pair(
            "Caption size",
            pick_list(sizes, Some(app.caption_size), Message::CaptionSize)
        ),
        style::pair(
            "Show times",
            toggler(app.show_times).on_toggle(Message::ShowTimes)
        ),
        row![
            button("Reset layout")
                .style(style::outlined(false))
                .on_press(Message::ResetLayout),
            Space::new().width(Fill),
            button("Done").on_press(Message::More(false)),
        ],
    ]
    .spacing(14)
    .into()
}

fn settings(app: &App) -> Element<'_, Message> {
    let item = |page, name| {
        button(text(name))
            .width(Fill)
            .padding([8, 10])
            .style(style::choice(app.settings_page == page))
            .on_press(Message::ShowSettings(page))
    };
    let sidebar = column![
        item(SettingsPage::General, "General"),
        item(SettingsPage::KeyboardShortcuts, "Keyboard Shortcuts"),
    ]
    .spacing(4)
    .padding(8)
    .width(180);
    let page = match app.settings_page {
        SettingsPage::General => general(app),
        SettingsPage::KeyboardShortcuts => column![
            text("Keyboard Shortcuts").size(17).font(style::BOLD),
            text("Nothing here yet.").style(style::muted),
        ]
        .spacing(16)
        .padding(24)
        .into(),
    };
    row![container(sidebar).height(Fill).style(style::surface), page].into()
}

fn general(app: &App) -> Element<'_, Message> {
    let ask = column![
        text("Ask before quitting during a session"),
        text("When off, the app stops the session and quits at once.")
            .size(12)
            .style(style::muted),
    ]
    .spacing(2);
    column![
        text("General").size(17).font(style::BOLD),
        style::pair(
            ask,
            toggler(app.settings.ask_before_quitting).on_toggle(Message::AskBeforeQuitting)
        ),
        text("Other settings are not available yet.").style(style::muted),
    ]
    .spacing(16)
    .padding(24)
    .max_width(560)
    .into()
}

fn quit(app: &App) -> Element<'_, Message> {
    column![
        text("Stop the session and quit?")
            .size(17)
            .font(style::BOLD),
        text("Captions are not saved."),
        checkbox(app.skip_next_time)
            .label("Quit without asking next time")
            .on_toggle(Message::SkipNextTime),
        row![
            Space::new().width(Fill),
            button("Cancel")
                .style(style::outlined(false))
                .on_press(Message::CancelQuit),
            button("Stop and quit")
                .style(button::danger)
                .on_press(Message::Quit),
        ]
        .spacing(8),
    ]
    .spacing(14)
    .into()
}

pub fn with_help(
    label: Element<'_, Message>,
    topic: Topic,
    display: Display,
) -> Element<'_, Message> {
    let help = button(center(style::icon(style::Icon::Help, display)))
        .width(24)
        .height(24)
        .padding(0)
        .style(style::choice(false))
        .on_press(Message::Help(topic));
    row![label, container(help).id(help_id(topic))]
        .spacing(4)
        .align_y(Alignment::Center)
        .into()
}

fn popup_view(app: &App, popup: Popup) -> Element<'_, Message> {
    let (content, anchor, width): (Element<'_, Message>, _, _) = match popup {
        Popup::Help(topic, anchor) => (text(help_message(topic)).into(), anchor, HELP_WIDTH),
        Popup::Layouts(anchor) => (layouts(app), anchor, LAYOUTS_WIDTH),
    };
    let content = opaque(
        container(content)
            .padding(12)
            .width(width)
            .style(style::boxed),
    );
    let place = beside(anchor, width, app.main_size);
    let area = container(content)
        .width(Fill)
        .height(Fill)
        .padding(padding::left(place.x).top(place.top).bottom(place.bottom));
    let area = if place.above {
        area.align_bottom(Fill)
    } else {
        area
    };
    opaque(mouse_area(area).on_press(Message::ClosePopup))
}

#[derive(Debug, PartialEq)]
struct Beside {
    x: f32,
    top: f32,
    bottom: f32,
    above: bool,
}

/// Places a message under its button, or above it in the lower half of the window.
fn beside(anchor: Rectangle, width: f32, window: Size) -> Beside {
    const MARGIN: f32 = 8.0;
    let above = anchor.center_y() > window.height / 2.0;
    Beside {
        x: anchor.x.min(window.width - width - MARGIN).max(MARGIN),
        top: if above {
            0.0
        } else {
            anchor.y + anchor.height + 4.0
        },
        bottom: if above {
            window.height - anchor.y + 4.0
        } else {
            0.0
        },
        above,
    }
}

fn layouts(app: &App) -> Element<'_, Message> {
    Column::with_children(Layout::ALL.map(|layout| {
        let allowed = app.workspace.allows(layout);
        button(
            row![
                picture(layout, app.display.mode, allowed),
                text(layout.name())
            ]
            .spacing(10)
            .align_y(Alignment::Center),
        )
        .width(Fill)
        .style(style::choice(app.workspace.layout() == layout))
        .on_press_maybe(allowed.then_some(Message::SetLayout(layout)))
        .into()
    }))
    .spacing(2)
    .into()
}

/// A small drawing of a layout's cells.
fn picture<'a>(layout: Layout, mode: Mode, allowed: bool) -> Element<'a, Message> {
    let color = match mode {
        Mode::Dark => Color::WHITE,
        _ => Color::BLACK,
    }
    .scale_alpha(if allowed { 0.6 } else { 0.25 });
    let cell = move || {
        container(Space::new())
            .width(FillPortion(1))
            .height(Fill)
            .style(move |_: &iced::Theme| container::background(color))
            .into()
    };
    let rows = (0..layout.rows()).map(|_| {
        Row::with_children((0..layout.columns()).map(|_| cell()))
            .spacing(2)
            .height(FillPortion(1))
            .into()
    });
    container(Column::with_children(rows).spacing(2))
        .width(30)
        .height(20)
        .into()
}

fn help_message(topic: Topic) -> &'static str {
    match topic {
        Topic::NameChecking => {
            "Checks player and manager names against the chosen match and corrects them in a separate panel. Needs a match."
        }
        Topic::KoreanTranslation => {
            "“From transcription” translates the original English and is faster. “After correction” waits for name checking, so names are more reliable."
        }
        Topic::MatchInfo => {
            "Gets the score, events, lineups and live text from Highlightly and the Guardian. Your audio and captions are never sent."
        }
        Topic::InfoDelay => {
            "Holds back the score and events so they do not appear before your video shows them."
        }
        Topic::WebRequests => {
            "Requests used today, and the daily limit. The service reports them, so use outside this app counts too. Wikipedia has no daily limit here, so its number covers only this run of the app."
        }
        Topic::ResponseTime => {
            "Time from sending a request to receiving the full reply. Latest is the newest reply, and the others are averages. Failed requests are left out. The first reply can be slow while a model loads."
        }
        Topic::Speed => {
            "Tokens are the small pieces of text a model writes. Transcription does not report tokens, so its speed is compared with real time: 24× means 24 seconds of audio handled in 1 second."
        }
        Topic::Omlx => {
            "The app on this Mac that runs the models. Memory is what its loaded models use, and the most it allows."
        }
        Topic::Problems => {
            "Failed: requests with no usable reply. Missed audio: stretches that were never captioned. Not checked: captions whose names could not be checked. No Korean: captions that could not be translated."
        }
        Topic::ProblemList => {
            "Up to 200 recent problems, kept until the app quits. Clear empties the list but not the numbers above it."
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn popups_stay_inside_the_window() {
        let window = Size::new(1500.0, 900.0);
        let button = |x, y| Rectangle::new(Point::new(x, y), Size::new(24.0, 24.0));
        let under = beside(button(200.0, 100.0), 320.0, window);
        assert_eq!((under.x, under.top, under.above), (200.0, 128.0, false));
        let corner = beside(button(1460.0, 860.0), 320.0, window);
        assert_eq!(
            (corner.x, corner.bottom, corner.above),
            (1172.0, 44.0, true)
        );
    }
}
