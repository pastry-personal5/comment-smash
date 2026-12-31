//! The Settings pages, and the short message about a connection test.

use std::fmt;

use iced::widget::{
    button, column, container, pick_list, row, scrollable, text, text_input, toggler,
};
use iced::{Alignment, Element, Fill, padding};

use super::shell::FIXED;
use super::{App, Message, SettingsPage, status, style};
use crate::app::connection::KeySource;
use crate::app::settings::{Address, Appearance, Host, INTERVAL_SECONDS, Settings, WINDOW_SECONDS};
use crate::domain::status::RequestFailure;

const PAGE_WIDTH: f32 = 560.0;

/// Text from the key field. It never appears in debug output.
#[derive(Clone, Default, PartialEq, Eq)]
pub struct Typed(pub String);

impl fmt::Debug for Typed {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Typed")
    }
}

/// What the connection fields hold until **Save and test**.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Draft {
    pub host: Host,
    pub port: String,
    /// Empty keeps the key in use.
    pub key: Typed,
}

impl Draft {
    pub fn new(address: Address) -> Self {
        Self {
            host: address.host,
            port: address.port.to_string(),
            key: Typed::default(),
        }
    }

    /// `None` if the port is not one.
    pub fn address(&self) -> Option<Address> {
        let port = self.port.trim().parse().ok().filter(|port| *port != 0)?;
        Some(Address {
            host: self.host,
            port,
        })
    }
}

/// A message that goes away by itself.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Notice {
    pub text: String,
    pub failed: bool,
}

pub fn failure(failure: RequestFailure, key: KeySource, address: Address) -> String {
    match failure {
        RequestFailure::Unreachable => {
            format!("oMLX is not running at {}.", address.socket())
        }
        RequestFailure::KeyRefused if key == KeySource::Missing => "Enter the oMLX key.".into(),
        RequestFailure::KeyRefused => "oMLX did not accept the key.".into(),
        RequestFailure::TimedOut => "oMLX did not reply in time.".into(),
        RequestFailure::ModelMissing | RequestFailure::Suppressed | RequestFailure::Unusable => {
            "Something replied, but not as oMLX does. Check the port.".into()
        }
    }
}

impl fmt::Display for Host {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::V4 => "127.0.0.1",
            Self::V6 => "::1",
        })
    }
}

impl fmt::Display for Appearance {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::MatchMacos => "Match macOS",
            Self::Light => "Light",
            Self::Dark => "Dark",
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Seconds(u32);

impl fmt::Display for Seconds {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} second{}", self.0, if self.0 == 1 { "" } else { "s" })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Model {
    id: String,
    missing: bool,
}

impl fmt::Display for Model {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.id)?;
        f.write_str(if self.missing { " (missing)" } else { "" })
    }
}

/// The models to choose from. The chosen one is always there, even if oMLX does not list it.
fn models(chosen: &str, listed: Option<&[String]>) -> Vec<Model> {
    let model = |id: &str, missing| Model {
        id: id.to_owned(),
        missing,
    };
    let known = listed.unwrap_or_default();
    let unlisted = !known.iter().any(|id| id == chosen);
    let first = unlisted.then(|| model(chosen, listed.is_some()));
    first
        .into_iter()
        .chain(known.iter().map(|id| model(id, false)))
        .collect()
}

pub fn view(app: &App) -> Element<'_, Message> {
    let item = |page, name| {
        button(text(name))
            .width(Fill)
            .padding([8, 10])
            .style(style::choice(app.settings_page == page))
            .on_press(Message::ShowSettings(page))
    };
    let sidebar = column![
        item(SettingsPage::General, "General"),
        item(SettingsPage::Transcribe, "Transcribe"),
        item(SettingsPage::NameChecking, "Name checking"),
        item(SettingsPage::KeyboardShortcuts, "Keyboard Shortcuts"),
    ]
    .spacing(4)
    .padding(8)
    .width(180);
    let page = match app.settings_page {
        SettingsPage::General => general(app),
        SettingsPage::Transcribe => transcribe(app),
        SettingsPage::NameChecking => name_checking(app),
        SettingsPage::KeyboardShortcuts => column![
            text("Keyboard Shortcuts").size(17).font(style::BOLD),
            text("Nothing here yet.").style(style::muted),
        ]
        .spacing(16)
        .into(),
    };
    row![
        container(sidebar).height(Fill).style(style::surface),
        scrollable(container(page).padding(24))
            .width(Fill)
            .height(Fill)
    ]
    .into()
}

fn labeled<'a>(name: &'a str, about: &'a str) -> Element<'a, Message> {
    column![text(name), text(about).size(12).style(style::muted)]
        .spacing(2)
        .into()
}

fn restore(page: SettingsPage, app: &App) -> Element<'static, Message> {
    button("Restore")
        .style(style::outlined(false))
        .on_press_maybe((!app.is_running()).then_some(Message::Restore(page)))
        .into()
}

fn fixed_note(app: &App) -> Option<Element<'static, Message>> {
    app.is_running()
        .then(|| text(FIXED).size(12).style(style::muted).into())
}

fn general(app: &App) -> Element<'_, Message> {
    column![
        text("General").size(17).font(style::BOLD),
        style::pair(
            labeled("Appearance", "Light or dark colors in every window."),
            pick_list(
                [Appearance::MatchMacos, Appearance::Light, Appearance::Dark],
                Some(app.settings.appearance),
                Message::Appearance
            )
        ),
        style::pair(
            labeled(
                "Ask before quitting during a session",
                "When off, the app stops the session and quits at once."
            ),
            toggler(app.settings.ask_before_quitting).on_toggle(Message::AskBeforeQuitting)
        ),
        omlx(app),
        highlightly(app),
        style::pair(
            labeled(
                "Logs",
                "Kept for one day. They never hold captions or keys."
            ),
            button("Show in Finder")
                .style(style::outlined(false))
                .on_press(Message::ShowLogs)
        ),
        restore(SettingsPage::General, app),
    ]
    .spacing(16)
    .max_width(PAGE_WIDTH)
    .into()
}

fn about_key(source: KeySource, not_saved: bool) -> &'static str {
    match source {
        _ if not_saved => "The key file could not be changed. This lasts until you quit.",
        KeySource::App => "Key saved. Leave this empty to keep it.",
        KeySource::Config => "Using the key from the config file.",
        KeySource::Missing => "No key yet.",
    }
}

fn key_hint(source: KeySource) -> &'static str {
    if source == KeySource::Missing {
        "Enter key"
    } else {
        "Enter a new key"
    }
}

fn highlightly(app: &App) -> Element<'_, Message> {
    let source = app.services.highlightly_key.source();
    let about = about_key(source, app.highlightly_key_not_saved);
    let key = text_input(key_hint(source), &app.highlightly_draft.0)
        .secure(true)
        .width(220)
        .on_input(|key| Message::HighlightlyKey(Typed(key)))
        .on_submit(Message::SaveHighlightlyKey);
    let has_draft = !app.highlightly_draft.0.is_empty();
    let note = if app.highlightly_key_unusable {
        Some(
            text("The key can hold only English letters, digits and symbols.")
                .size(12)
                .style(text::danger),
        )
    } else {
        has_draft.then(|| text("Not saved yet.").size(12).style(style::muted))
    };
    let body = column![
        text("Finds the day’s matches. Get a free key at highlightly.net.")
            .size(12)
            .style(style::muted),
        style::pair(labeled("API key", about), key),
        row![
            container(note).width(Fill),
            button("Remove key")
                .style(style::outlined(false))
                .on_press_maybe(
                    (source == KeySource::App).then_some(Message::RemoveHighlightlyKey)
                ),
            button("Save key").on_press_maybe(has_draft.then_some(Message::SaveHighlightlyKey)),
        ]
        .spacing(8)
        .align_y(Alignment::Center),
    ]
    .spacing(12);
    style::card(text("Highlightly").font(style::BOLD).into(), body).into()
}

fn omlx(app: &App) -> Element<'_, Message> {
    let can_change = !app.is_running();
    let source = app.services.connection.key.source();
    let about_key = about_key(source, app.key_not_saved);
    let hint = key_hint(source);
    let host: Element<'_, Message> = if can_change {
        pick_list([Host::V4, Host::V6], Some(app.draft.host), Message::Host)
            .width(220)
            .into()
    } else {
        super::shell::fixed(app.draft.host)
    };
    let port = text_input("8196", &app.draft.port)
        .width(220)
        .on_input_maybe(can_change.then_some(Message::Port))
        .on_submit_maybe(can_change.then_some(Message::SaveAndTest));
    let key = text_input(hint, &app.draft.key.0)
        .secure(true)
        .width(220)
        .on_input_maybe(can_change.then_some(|key| Message::Key(Typed(key))))
        .on_submit_maybe(can_change.then_some(Message::SaveAndTest));
    let unsaved = app.draft != Draft::new(app.settings.omlx);
    let note: Option<Element<'_, Message>> = match &app.connection_problem {
        _ if !can_change => fixed_note(app),
        Some(problem) => Some(text(problem).size(12).style(text::danger).into()),
        None if unsaved => Some(
            text("Not saved yet. Press Save and test.")
                .size(12)
                .style(style::muted)
                .into(),
        ),
        None => None,
    };
    let body = column![
        style::pair(
            text(status::service_state(app)),
            button("Check again")
                .padding([2, 10])
                .style(style::outlined(false))
                .on_press(Message::CheckService)
        ),
        style::pair(labeled("Host", "Always this Mac."), host),
        style::pair(labeled("Port", "A number from 1 to 65535."), port),
        style::pair(labeled("API key", about_key), key),
        row![
            // Beside the buttons, so that they stay in place when it appears.
            container(note).width(Fill),
            button("Remove key")
                .style(style::outlined(false))
                .on_press_maybe(
                    (can_change && source == KeySource::App).then_some(Message::RemoveKey)
                ),
            button("Save and test").on_press_maybe(can_change.then_some(Message::SaveAndTest)),
        ]
        .spacing(8)
        .align_y(Alignment::Center),
    ]
    .spacing(12);
    style::card(text("oMLX").font(style::BOLD).into(), body).into()
}

/// The choice of a model, and what is wrong with it.
fn model_choice<'a>(
    app: &'a App,
    label: Element<'a, Message>,
    chosen: &'a str,
    listed: Option<&[String]>,
    message: fn(String) -> Message,
) -> Element<'a, Message> {
    let models = models(chosen, listed);
    let selected = models.iter().find(|model| model.id == chosen).cloned();
    let missing = selected.as_ref().is_some_and(|model| model.missing);
    let control = if app.is_running() {
        super::shell::fixed(chosen)
    } else {
        pick_list(models, selected, move |model: Model| message(model.id))
            .width(330)
            .into()
    };
    column![
        style::pair(label, control),
        missing.then(|| {
            text("oMLX does not have this model. Add it there, or choose another.")
                .size(12)
                .style(text::danger)
        }),
        listed.is_none().then(|| {
            text("The other models appear once oMLX answers.")
                .size(12)
                .style(style::muted)
        }),
    ]
    .spacing(16)
    .into()
}

fn name_checking(app: &App) -> Element<'_, Message> {
    column![
        text("Name checking").size(17).font(style::BOLD),
        fixed_note(app),
        model_choice(
            app,
            labeled(
                "Name checking model",
                "Finds misheard names. Pick a model that can chat."
            ),
            &app.settings.name_checking.model,
            app.text_models.as_deref(),
            Message::NameModel,
        ),
        restore(SettingsPage::NameChecking, app),
    ]
    .spacing(16)
    .max_width(PAGE_WIDTH)
    .into()
}

fn transcribe(app: &App) -> Element<'_, Message> {
    let chosen = &app.settings.transcription;
    let window = Seconds(chosen.window_seconds);
    let interval = Seconds(chosen.interval_seconds);
    let controls: [Element<'_, Message>; 2] = if app.is_running() {
        [super::shell::fixed(window), super::shell::fixed(interval)]
    } else {
        [
            pick_list(WINDOW_SECONDS.map(Seconds), Some(window), |seconds| {
                Message::WindowSeconds(seconds.0)
            })
            .into(),
            pick_list(INTERVAL_SECONDS.map(Seconds), Some(interval), |seconds| {
                Message::IntervalSeconds(seconds.0)
            })
            .into(),
        ]
    };
    let [window, interval] = controls;
    column![
        text("Transcribe").size(17).font(style::BOLD),
        fixed_note(app),
        model_choice(
            app,
            labeled("Transcription model", "Turns speech into English text."),
            &chosen.model,
            app.models.as_deref(),
            Message::Model,
        ),
        style::pair(
            labeled(
                "Audio in each request",
                "More audio shows words sooner, but they change more often."
            ),
            window
        ),
        style::pair(
            labeled(
                "Send a request every",
                "2 seconds is less work for the Mac, but captions come later."
            ),
            interval
        ),
        restore(SettingsPage::Transcribe, app),
    ]
    .spacing(16)
    .max_width(PAGE_WIDTH)
    .into()
}

/// Shown over any screen. It takes no clicks.
pub fn notice(notice: &Notice) -> Element<'_, Message> {
    let color = if notice.failed {
        text::danger
    } else {
        text::default
    };
    let message = container(text(&notice.text).style(color))
        .padding([10, 16])
        .style(style::boxed);
    container(message)
        .center_x(Fill)
        .align_bottom(Fill)
        .padding(padding::bottom(24))
        .into()
}

/// The first-launch values of a page. The key and everything outside the page stay.
pub fn restored(page: SettingsPage, settings: &mut Settings) {
    let first = Settings::default();
    match page {
        SettingsPage::General => {
            settings.appearance = first.appearance;
            settings.ask_before_quitting = first.ask_before_quitting;
            settings.omlx = first.omlx;
        }
        SettingsPage::Transcribe => settings.transcription = first.transcription,
        SettingsPage::NameChecking => settings.name_checking.model = first.name_checking.model,
        SettingsPage::KeyboardShortcuts => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_real_ports_are_accepted() {
        let port = |port: &str| {
            let draft = Draft {
                port: port.into(),
                ..Draft::new(Address::default())
            };
            draft.address().map(|address| address.port)
        };
        assert_eq!(port(" 9000 "), Some(9000));
        assert_eq!((port("1"), port("65535")), (Some(1), Some(65535)));
        for bad in ["", "0", "65536", "-1", "80a", "8 0"] {
            assert_eq!(port(bad), None, "{bad}");
        }
    }

    #[test]
    fn each_test_failure_has_its_own_message() {
        use RequestFailure::*;
        let address = Address::default();
        let mut messages: Vec<_> = [Unreachable, KeyRefused, TimedOut, Unusable]
            .map(|kind| failure(kind, KeySource::App, address))
            .into();
        messages.push(failure(KeyRefused, KeySource::Missing, address));
        messages.sort();
        messages.dedup();
        assert_eq!(messages.len(), 5);
    }

    #[test]
    fn a_missing_model_is_marked_and_kept() {
        let names = |listed: Option<&[String]>| -> Vec<String> {
            let models = models("mine", listed);
            models.iter().map(ToString::to_string).collect()
        };
        assert_eq!(names(None), ["mine"]);
        let other = ["other".to_owned()];
        assert_eq!(names(Some(&other)), ["mine (missing)", "other"]);
        let both = ["other".to_owned(), "mine".to_owned()];
        assert_eq!(names(Some(&both)), ["other", "mine"]);
    }

    #[test]
    fn typed_keys_stay_out_of_debug_output() {
        let draft = Draft {
            key: Typed("secret".into()),
            ..Draft::new(Address::default())
        };
        let message = Message::Key(Typed("secret".into()));
        assert!(!format!("{draft:?} {message:?}").contains("secret"));
    }
}
