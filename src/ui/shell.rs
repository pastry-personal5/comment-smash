//! The main window: sidebar, toolbar, dialogs and help messages.

use iced::theme::Mode;
use iced::widget::{
    Column, Row, Space, button, center, checkbox, column, container, mouse_area, opaque, pick_list,
    pin, row, stack, text, toggler, tooltip,
};
use iced::{Alignment, Color, Element, Fill, FillPortion, Point, Rectangle, Size, mouse, padding};

use super::style::Display;
use super::symbols::Symbol;
use super::workspace::{Layout, Panel};
use super::{
    App, AudioSource, CAPTION_SIZES, DIALOG_MARGIN, Delay, Dialog, LAYOUT_ID, Message, Popup,
    Screen, Topic, corrections, elapsed, help_id, panels, quick_edit, recordings, set_aside,
    settings, setup, status, style,
};
use crate::app::settings::{INFO_DELAYS, KoreanMode};
use crate::domain::session::{Failure, Outcome, State};

const HELP_WIDTH: f32 = 320.0;
/// How far a page or a message moves into its place.
const PAGE_SLIDE: f32 = 12.0;
const LAYOUTS_WIDTH: f32 = 180.0;
pub const FIXED: &str = "Can change after Stop.";

pub fn view(app: &App) -> Element<'_, Message> {
    let screen = match app.screen {
        Screen::Transcribe => column![
            toolbar(app),
            message_bar(app),
            recording_bar(app),
            panels::grid(app)
        ]
        .into(),
        Screen::Status => status::view(app),
        Screen::Recordings => recordings::view(app),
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
    if let Some(dialog) = app.dialog().or(app.motion.closing) {
        layers = layers.push(dialog_view(app, dialog));
    }
    if app.motion.is_dialog_moving() {
        // A second click on **Start** or **Done** must not do anything. **Start** of Match setup
        // is where **Done** of Settings was.
        layers = layers.push(opaque(Space::new().width(Fill).height(Fill)));
    }
    if let Some(popup) = app.popup {
        layers = layers.push(popup_view(app, popup));
    }
    if app.quit_asked {
        let question = container(quit(app))
            .padding(20)
            .width(460)
            .style(style::dialog);
        layers = layers.push(over(question, Message::CancelQuit, 1.0, 1.0));
    }
    if let Some(notice) = &app.notice {
        layers = layers.push(settings::notice(notice));
    }
    layers.into()
}

fn sidebar(app: &App) -> Element<'_, Message> {
    let new = app.status.problems.new;
    let count = (new > 0).then(|| text(new).size(12).font(style::BOLD));
    let item = |symbol, name, count| {
        row![
            app.symbols.view(symbol, 18.0, ""),
            text(name).width(Fill),
            count
        ]
        .spacing(10)
        .align_y(Alignment::Center)
        .into()
    };
    let items = vec![
        (
            item(Symbol::Transcribe, "Transcribe", None),
            Message::Show(Screen::Transcribe),
        ),
        (
            item(Symbol::Status, "Status", count),
            Message::Show(Screen::Status),
        ),
        (
            item(Symbol::Recordings, "Recordings", None),
            Message::Show(Screen::Recordings),
        ),
    ];
    let gear = button(center(app.symbols.view(Symbol::Settings, 18.0, "⚙")))
        .width(ITEM_HEIGHT)
        .height(ITEM_HEIGHT)
        .padding(0)
        .style(style::choice(false))
        .on_press(Message::Open(Dialog::Settings));
    let name = container(text("Settings").size(12))
        .padding([4, 8])
        .style(style::boxed);
    let gear = tooltip(gear, name, tooltip::Position::Top).gap(4);
    container(column![
        choices(items, app.motion.screens()),
        Space::new().height(Fill),
        container(gear).align_right(Fill),
    ])
    .padding(10)
    .width(160)
    .height(Fill)
    .style(style::tinted)
    .into()
}

const ITEM_HEIGHT: f32 = 36.0;
const ITEM_SPACING: f32 = 4.0;

/// The items of a sidebar, one below the other. `selected` counts from the first, and is between
/// two items while the selection moves.
pub fn choices<'a>(
    items: Vec<(Element<'a, Message>, Message)>,
    selected: f32,
) -> Element<'a, Message> {
    let selection = container(Space::new())
        .width(Fill)
        .height(ITEM_HEIGHT)
        .style(style::selection);
    let y = selected * (ITEM_HEIGHT + ITEM_SPACING);
    let items = items.into_iter().map(|(content, message)| {
        button(container(content).center_y(Fill))
            .width(Fill)
            .height(ITEM_HEIGHT)
            .padding([0, 10])
            .style(style::choice(false))
            .on_press(message)
            .into()
    });
    stack![Column::with_children(items).spacing(ITEM_SPACING)]
        .push_under(pin(selection).y(y))
        .into()
}

/// A page beside its own sidebar, which is plain to differ from the main one.
pub fn with_choices<'a>(
    items: Vec<(Element<'a, Message>, Message)>,
    selected: f32,
    page: Element<'a, Message>,
    shown: f32,
) -> Element<'a, Message> {
    let divider = container(Space::new())
        .width(1)
        .height(Fill)
        .style(style::line);
    row![
        container(choices(items, selected)).padding(10).width(200),
        divider,
        container(page)
            .width(Fill)
            .height(Fill)
            .padding(padding::top(PAGE_SLIDE * (1.0 - shown))),
    ]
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
    let (message, fix) = problem(app)?;
    let fix = fix.map(|(name, message)| {
        button(name)
            .style(style::outlined(false))
            .on_press_maybe(message)
    });
    Some(bar(row![text(message).width(Fill), fix]
        .spacing(12)
        .align_y(Alignment::Center)))
}

fn bar<'a>(content: impl Into<Element<'a, Message>>) -> Element<'a, Message> {
    let bar = container(content)
        .padding([8, 12])
        .width(Fill)
        .style(style::boxed);
    container(bar).padding(padding::horizontal(10)).into()
}

/// Why nothing is recorded although **Record** is on.
fn recording_bar(app: &App) -> Option<Element<'_, Message>> {
    let trouble = app.recorder.trouble.filter(|_| app.settings.record)?;
    Some(bar(text(recordings::stopped(trouble))))
}

/// A button's name, and what it does unless it is disabled.
type Fix = (&'static str, Option<Message>);

/// What to say about the last session, and the button that can help.
fn problem(app: &App) -> Option<(String, Option<Fix>)> {
    let session = app.session.as_ref()?;
    let State::Ended(outcome) = session.snapshot.state else {
        return None;
    };
    let failure = match outcome {
        Outcome::Stopped | Outcome::Cancelled => return None,
        Outcome::Incomplete => {
            return Some(("The last few seconds could not be captioned.".into(), None));
        }
        Outcome::Interrupted(failure) => failure,
    };
    // Only a failure to reach oMLX is checked again.
    let failure = match session.checked {
        Some(Ok(())) => return Some(("oMLX is running. Press Start.".into(), None)),
        Some(Err(newer)) => newer,
        None => failure,
    };
    let fix = match failure {
        Failure::AudioPermission => Some((
            "Open System Settings",
            Some(Message::ShowAudioSetting(session.snapshot.source)),
        )),
        Failure::ServiceUnreachable if app.checking_service => Some(("Checking…", None)),
        Failure::ServiceUnreachable => Some(("Check again", Some(Message::CheckService))),
        Failure::ModelMissing => Some(("Open Settings", Some(Message::ChooseModel))),
        _ => None,
    };
    let reason = reason(failure, &session.model);
    // Without a time, the session never started listening.
    let message = match session.listening_since {
        Some(_) => format!("Stopped at {}. {reason}", elapsed(session.elapsed)),
        None => reason,
    };
    Some((message, fix))
}

fn reason(failure: Failure, model: &str) -> String {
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
            "oMLX did not accept the key. Check it in Settings → General, then press Start."
        }
        Failure::ModelMissing => {
            return format!(
                "oMLX does not have the transcription model {model}. Add it there or choose another in Settings → Transcribe, then press Start."
            );
        }
        Failure::RecognitionFailing => "Transcription kept failing. Check oMLX, then press Start.",
    }
    .to_owned()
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
        fixed(app.settings.audio_source)
    } else {
        pick_list(
            [AudioSource::SystemAudio, AudioSource::Microphone],
            Some(app.settings.audio_source),
            Message::AudioSource,
        )
        .into()
    };
    let shown = |panel, name| {
        button(name)
            .style(style::outlined(app.settings.workspace.is_visible(panel)))
            .on_press(Message::Toggle(panel))
    };
    let session = row![
        start,
        state,
        source,
        text("Record"),
        record_switch(app),
        button(text(match_name(app)).wrapping(text::Wrapping::None))
            .style(style::outlined(false))
            .on_press_maybe((!running).then_some(Message::Open(Dialog::Setup))),
        running.then(|| {
            let note = text(FIXED).size(12).style(style::muted);
            note.wrapping(text::Wrapping::None)
        }),
    ]
    .spacing(8)
    .align_y(Alignment::Center);
    let bar = row![
        // In a small window, a long match name must not push the buttons out.
        container(session).width(Fill).clip(true),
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
            .on_press(Message::Open(Dialog::More)),
    ]
    .spacing(8)
    .align_y(Alignment::Center);
    container(bar).padding([8, 10]).width(Fill).into()
}

/// The match of the session, or of the next one.
fn match_name(app: &App) -> String {
    let session = app.session.as_ref().filter(|session| session.is_running());
    let name = match session {
        Some(session) => session.match_name.clone(),
        None => app.matches.choice.as_ref().map(|choice| choice.name()),
    };
    match name {
        Some(name) => name,
        None if session.is_some() => "No match".into(),
        None => "Choose match".into(),
    }
}

/// A setting that cannot change during a session.
pub fn fixed<'a>(value: impl ToString) -> Element<'a, Message> {
    button(text(value.to_string()))
        .style(style::outlined(false))
        .into()
}

fn dialog_view(app: &App, dialog: Dialog) -> Element<'_, Message> {
    let (place, backdrop) = (app.motion.dialog(), app.motion.backdrop());
    let content = match dialog {
        Dialog::SetAside => container(set_aside::view(app))
            .padding(20)
            .width(set_aside::WIDTH),
        Dialog::More => container(more(app)).padding(20).width(460),
        Dialog::Setup => sized(app, dialog, setup::view(app)),
        Dialog::Settings => sized(app, dialog, settings::view(app)),
        Dialog::Advanced => container(corrections::advanced(app))
            .padding(20)
            .width(corrections::ADVANCED_WIDTH),
        Dialog::Corrections => container(corrections::editor(app))
            .padding(20)
            .width(corrections::EDITOR_SIZE.width)
            .height(corrections::EDITOR_SIZE.height),
        Dialog::DeleteRecording => container(recordings::delete(app))
            .padding(20)
            .width(recordings::DELETE_WIDTH),
        Dialog::Quick => {
            let both = container(quick_edit::view(app));
            return over(both, Message::CloseDialog, place, backdrop);
        }
    };
    over(
        content.style(style::dialog),
        Message::CloseDialog,
        place,
        backdrop,
    )
}

/// A large dialog, with a corner to drag.
fn sized<'a>(
    app: &'a App,
    dialog: Dialog,
    content: Element<'a, Message>,
) -> container::Container<'a, Message> {
    let corner = mouse_area(container(app.symbols.view(Symbol::Resize, 10.0, "")).padding(5))
        .on_press(Message::PressCorner(dialog))
        .interaction(mouse::Interaction::ResizingDiagonallyDown);
    let corner = container(corner).align_right(Fill).align_bottom(Fill);
    let size = app.dialog_size(dialog);
    container(stack![content, corner])
        .width(size.width)
        .height(size.height)
}

/// Shows a dialog over the window. `place` and `backdrop` go from 0 to 1 while it opens.
fn over<'a>(
    content: container::Container<'a, Message>,
    close: Message,
    place: f32,
    backdrop: f32,
) -> Element<'a, Message> {
    // The content is in the middle of what the padding leaves, so it moves by half of it. No
    // dialog is closer to the edge than that.
    let slide = padding::top(2.0 * DIALOG_MARGIN * (1.0 - place));
    let area = center(opaque(content))
        .padding(slide)
        .style(style::backdrop(backdrop));
    opaque(mouse_area(area).on_press(close))
}

fn more(app: &App) -> Element<'_, Message> {
    let running = app.is_running();
    let help = |name, topic| with_help(text(name).into(), topic, app.display);
    let sizes: Vec<u32> = CAPTION_SIZES.step_by(2).collect();
    column![
        text("More").size(17).font(style::BOLD),
        style::pair(help("Name checking", Topic::NameChecking), name_switch(app)),
        needs_match(app),
        style::pair(
            help("Korean translation", Topic::KoreanTranslation),
            korean_choice(app)
        ),
        running.then(|| {
            text("Name checking and Korean translation can change after Stop.")
                .size(12)
                .style(style::muted)
        }),
        style::pair(
            help("Match info", Topic::MatchInfo),
            toggler(app.settings.match_info).on_toggle(Message::MatchInfo)
        ),
        style::pair(
            help("Info delay", Topic::InfoDelay),
            pick_list(
                INFO_DELAYS.map(Delay),
                Some(Delay(app.settings.info_delay)),
                Message::Delay
            )
        ),
        style::pair(
            "Caption size",
            pick_list(sizes, Some(app.settings.caption_size), Message::CaptionSize)
        ),
        style::pair(
            "Show times",
            toggler(app.settings.show_times).on_toggle(Message::ShowTimes)
        ),
        row![
            button("Reset layout")
                .style(style::outlined(false))
                .on_press(Message::ResetLayout),
            Space::new().width(Fill),
            button("Done").on_press(Message::CloseDialog),
        ],
    ]
    .spacing(14)
    .into()
}

/// The saved choice stays while no match is chosen, but the switch shows that nothing is checked.
pub fn name_switch(app: &App) -> Element<'_, Message> {
    let can_change = !app.is_running() && app.matches.choice.is_some();
    toggler(app.checks_names())
        .on_toggle_maybe(can_change.then_some(Message::NameChecking))
        .into()
}

pub fn korean_choice(app: &App) -> Element<'_, Message> {
    let chosen = app.settings.korean_translation;
    if app.is_running() {
        return fixed(chosen);
    }
    // After correction needs Name checking, and a pick list cannot dim one choice.
    let modes = [
        KoreanMode::Off,
        KoreanMode::FromTranscription,
        KoreanMode::AfterCorrection,
    ];
    let modes = &modes[..if app.checks_names() { 3 } else { 2 }];
    pick_list(modes.to_vec(), Some(chosen), Message::Korean).into()
}

/// Can change at any time. The dot is there while audio is recorded.
pub fn record_switch(app: &App) -> Element<'_, Message> {
    // Its place stays, so that the switch never moves under the pointer.
    let dot = app.recorder.folder.is_some();
    let dot = text(if dot { "●" } else { "" })
        .size(10)
        .style(text::danger);
    let dot = container(dot).width(10);
    row![dot, toggler(app.settings.record).on_toggle(Message::Record)]
        .spacing(6)
        .align_y(Alignment::Center)
        .into()
}

pub fn needs_match(app: &App) -> Option<Element<'_, Message>> {
    let note = || text("Choose a match first.").size(12).style(style::muted);
    app.matches.choice.is_none().then(|| note().into())
}

fn quit(app: &App) -> Element<'_, Message> {
    column![
        text("Stop the session and quit?")
            .size(17)
            .font(style::BOLD),
        text(if app.recorder.folder.is_some() {
            "The recording is saved up to now."
        } else {
            "Captions are not saved."
        }),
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
    // It moves away from its button.
    let slide = PAGE_SLIDE * (1.0 - app.motion.popup());
    let (top, bottom) = (place.top - slide, place.bottom - slide);
    let area = container(content).width(Fill).height(Fill).padding(
        padding::left(place.x)
            .top(top.max(0.0))
            .bottom(bottom.max(0.0)),
    );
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
        let allowed = app.settings.workspace.allows(layout);
        button(
            row![
                picture(layout, app.display.mode, allowed),
                text(layout.name())
            ]
            .spacing(10)
            .align_y(Alignment::Center),
        )
        .width(Fill)
        .style(style::choice(app.settings.workspace.layout() == layout))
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
        Topic::Match => {
            "The list holds every match today with a Premier League club. The match tells the app which players to expect. Without one, English captions still work, but names are not checked."
        }
        Topic::Squads => {
            "The players and managers of both clubs, from Wikipedia or your match sheet. Name checking and translation use their names."
        }
        Topic::AutoCorrection => {
            "Your own corrections for each team, such as Sacker → Saka. English ones show in Corrected English. Korean ones tell the translation which spelling to use. They apply to confirmed captions from the next Start."
        }
        Topic::AudioSource => {
            "System audio is what this Mac plays, such as a stream in the browser. Microphone is for a TV or radio in the room."
        }
        Topic::Record => {
            "Saves the audio, captions and translations of each session in a folder on this Mac, about 115 MB an hour. You can turn it on and off at any time. Recordings lists them."
        }
        Topic::Highlightly => {
            "The service that lists the matches and sends scores, events and lineups. Its free plan limits the requests in a day. Status shows how many are used."
        }
        Topic::Requests => {
            "The app sends the last seconds of audio again and again. Words that stay the same between requests are confirmed."
        }
        Topic::Sampling => {
            "How the model picks each word. At temperature 0 it always takes the likeliest one, so Top-p and Top-k do nothing."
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

    #[tokio::test]
    async fn each_button_appears_only_with_the_problem_it_can_fix() {
        use crate::ui::tests::{app, reach, send};
        let mut app = app();
        app.settings.audio_source = AudioSource::Microphone;
        send(&mut app, [Message::StartOrStop]);
        assert!(problem(&app).is_none());
        // The source of the session counts, not the next one.
        let fix = |app: &mut App, failure| {
            reach(app, State::Ended(Outcome::Interrupted(failure)));
            send(app, [Message::AudioSource(AudioSource::SystemAudio)]);
            problem(app).unwrap().1
        };
        assert!(matches!(
            fix(&mut app, Failure::AudioPermission),
            Some((_, Some(Message::ShowAudioSetting(AudioSource::Microphone))))
        ));
        assert!(matches!(
            fix(&mut app, Failure::ServiceUnreachable),
            Some(("Check again", Some(Message::CheckService)))
        ));
        assert!(matches!(
            fix(&mut app, Failure::ModelMissing),
            Some((_, Some(Message::ChooseModel)))
        ));
        for failure in [
            Failure::NoAudioDevice,
            Failure::DeviceNotOutputOnly,
            Failure::AudioFormat,
            Failure::AudioLost,
            Failure::KeyRefused,
            Failure::RecognitionFailing,
        ] {
            assert!(fix(&mut app, failure).is_none());
        }
        for outcome in [Outcome::Stopped, Outcome::Cancelled] {
            reach(&mut app, State::Ended(outcome));
            assert!(problem(&app).is_none());
        }
        reach(&mut app, State::Ended(Outcome::Incomplete));
        assert!(problem(&app).unwrap().1.is_none());
        send(&mut app, [Message::ChooseModel]);
        assert_eq!(app.dialog(), Some(Dialog::Settings));
        assert_eq!(app.settings_page, crate::ui::SettingsPage::Transcribe);
    }

    #[tokio::test]
    async fn checking_again_says_whether_omlx_is_back() {
        use crate::app::status::ServiceStatus;
        use crate::ui::tests::{app, reach, send};
        let mut app = app();
        let running = || ServiceStatus {
            version: "1".into(),
            models_loaded: 1,
            memory_used: 1,
            memory_max: None,
        };
        send(&mut app, [Message::StartOrStop]);
        // An answer from before the failure says nothing about it.
        send(&mut app, [Message::Service(0, Ok(running()))]);
        let gone = Failure::ServiceUnreachable;
        reach(&mut app, State::Ended(Outcome::Interrupted(gone)));
        assert!(problem(&app).unwrap().0.contains("not running"));
        send(&mut app, [Message::CheckService]);
        assert!(matches!(problem(&app).unwrap().1, Some((_, None))));
        send(&mut app, [Message::Service(0, Err(gone))]);
        assert!(matches!(problem(&app).unwrap().1, Some((_, Some(_)))));
        send(&mut app, [Message::Service(0, Ok(running()))]);
        let (message, fix) = problem(&app).unwrap();
        assert_eq!(message, "oMLX is running. Press Start.");
        assert!(fix.is_none() && !app.is_running());
    }

    /// Clicks every place along the toolbar of a real layout.
    #[tokio::test]
    async fn one_toolbar_click_sends_one_message() {
        use crate::ui::tests::app;
        use iced::advanced::renderer::Headless;
        use iced::advanced::widget::Tree;
        use iced::advanced::{Layout, Shell, clipboard, layout};
        let app = app();
        let renderer = <iced::Renderer as Headless>::new(style::REGULAR, 16.0.into(), None);
        let renderer = renderer.await.unwrap();
        for size in [Size::new(1050.0, 60.0), Size::new(1350.0, 60.0)] {
            let mut bar = toolbar(&app);
            let mut tree = Tree::new(&bar);
            let limits = layout::Limits::new(Size::ZERO, size);
            let node = bar.as_widget_mut().layout(&mut tree, &renderer, &limits);
            let mut toggled = Vec::new();
            for x in (0..size.width as u32).step_by(6) {
                let at = Point::new(x as f32, node.size().height / 2.0);
                let mut sent = Vec::new();
                for event in [
                    mouse::Event::CursorMoved { position: at },
                    mouse::Event::ButtonPressed(mouse::Button::Left),
                    mouse::Event::ButtonReleased(mouse::Button::Left),
                ] {
                    bar.as_widget_mut().update(
                        &mut tree,
                        &iced::Event::Mouse(event),
                        Layout::new(&node),
                        mouse::Cursor::Available(at),
                        &renderer,
                        &mut clipboard::Null,
                        &mut Shell::new(&mut sent),
                        &Rectangle::with_size(size),
                    );
                }
                assert!(sent.len() <= 1, "{sent:?}");
                if let Some(Message::Toggle(panel)) = sent.pop()
                    && toggled.last() != Some(&panel)
                {
                    toggled.push(panel);
                }
            }
            assert_eq!(toggled, Panel::ALL);
        }
    }
}
