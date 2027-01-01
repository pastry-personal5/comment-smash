//! The Settings pages, and the short message about a connection test.

use std::fmt;

use iced::widget::{
    Column, Space, button, column, container, pick_list, row, scrollable, text, text_input, toggler,
};
use iced::{Alignment, Element, Fill, padding};

use super::shell::{self, FIXED};
use super::{App, Message, SettingsPage, Topic, shortcuts, status, style};
use crate::app::connection::KeySource;
use crate::app::settings::{
    Address, Appearance, CLEAR_SECONDS, CONTEXT_CAPTIONS, CaptionStyle, Host, INTERVAL_SECONDS,
    MOST_TOKENS, NameColors, REPETITION_PENALTIES, Settings, TEMPERATURES, TOP_KS, TOP_PS,
    TRANSLATION_MODEL, Translation, WINDOW_SECONDS,
};
use crate::domain::status::RequestFailure;

const PAGE_WIDTH: f32 = 640.0;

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

impl fmt::Display for CaptionStyle {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Simple => "Simple",
            Self::Traditional => "Traditional",
            Self::Vivid => "Vivid",
        })
    }
}

impl fmt::Display for NameColors {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::HomeAndAway => "Home and away",
            Self::Club => "Club colors",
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
    // In the order of `SettingsPage`.
    let items = [
        (SettingsPage::General, "General"),
        (SettingsPage::Appearance, "Appearance"),
        (SettingsPage::Transcribe, "Transcribe"),
        (SettingsPage::NameChecking, "Name checking"),
        (SettingsPage::Translate, "Translate"),
        (SettingsPage::KeyboardShortcuts, "Keyboard Shortcuts"),
    ];
    let items = items.map(|(page, name)| (text(name).into(), Message::ShowSettings(page)));
    let page = match app.settings_page {
        SettingsPage::General => general(app),
        SettingsPage::Appearance => appearance(app),
        SettingsPage::Transcribe => transcribe(app),
        SettingsPage::NameChecking => name_checking(app),
        SettingsPage::Translate => translate(app),
        SettingsPage::KeyboardShortcuts => keyboard_shortcuts(),
    };
    let page = scrollable(container(page).center_x(Fill).padding(24))
        .width(Fill)
        .height(Fill);
    let motion = &app.motion;
    let (selected, shown) = (motion.settings_pages(), motion.settings());
    let line = || {
        container(Space::new())
            .width(Fill)
            .height(1)
            .style(style::line)
    };
    let done = button("Done").on_press(Message::CloseDialog);
    column![
        container(text("Settings").size(20).font(style::BOLD)).padding([14, 20]),
        line(),
        container(shell::with_choices(
            items.into(),
            selected,
            page.into(),
            shown
        ))
        .height(Fill),
        line(),
        container(done).align_right(Fill).padding([12, 20]),
    ]
    .into()
}

fn title(name: &str) -> Element<'_, Message> {
    text(name).size(15).font(style::BOLD).into()
}

fn helped<'a>(app: &App, name: &'a str, topic: Topic) -> Element<'a, Message> {
    shell::with_help(title(name), topic, app.display)
}

/// The settings of a card.
fn rows<'a, const N: usize>(rows: [Element<'a, Message>; N]) -> Column<'a, Message> {
    Column::with_children(rows).spacing(16)
}

fn keyboard_shortcuts<'a>() -> Element<'a, Message> {
    let list = shortcuts::ALL.map(|shortcut| {
        row![
            text(shortcut.shown).font(style::BOLD).width(200),
            text(shortcut.about).width(Fill)
        ]
        .into()
    });
    column![
        text("Keyboard Shortcuts").size(17).font(style::BOLD),
        text("These work while any window of the app is active. They cannot be changed.")
            .size(12)
            .style(style::muted),
        style::card(
            title("All shortcuts"),
            Column::with_children(list).spacing(12)
        ),
    ]
    .spacing(16)
    .max_width(PAGE_WIDTH)
    .into()
}

fn labeled<'a>(name: &'a str, about: &'a str) -> Element<'a, Message> {
    column![text(name), text(about).size(12).style(style::muted)]
        .spacing(2)
        .into()
}

fn restore(page: SettingsPage, app: &App) -> Element<'static, Message> {
    // A session fixes nothing on the Appearance page.
    let can_change = !app.is_running() || page == SettingsPage::Appearance;
    button("Restore")
        .style(style::outlined(false))
        .on_press_maybe(can_change.then_some(Message::Restore(page)))
        .into()
}

fn fixed_note(app: &App) -> Option<Element<'static, Message>> {
    app.is_running()
        .then(|| text(FIXED).size(12).style(style::muted).into())
}

fn appearance(app: &App) -> Element<'_, Message> {
    let settings = &app.settings;
    let colors: Element<'_, Message> = if settings.caption_style == CaptionStyle::Vivid {
        pick_list(
            [NameColors::HomeAndAway, NameColors::Club],
            Some(settings.name_colors),
            Message::NameColors,
        )
        .into()
    } else {
        shell::fixed(settings.name_colors)
    };
    let seconds = Seconds(settings.clear_seconds);
    let every: Element<'_, Message> = if settings.clear_captions {
        pick_list(CLEAR_SECONDS.map(Seconds), Some(seconds), |seconds| {
            Message::ClearSeconds(seconds.0)
        })
        .into()
    } else {
        shell::fixed(seconds)
    };
    column![
        text("Appearance").size(17).font(style::BOLD),
        style::card(
            title("Theme"),
            rows([style::pair(
                labeled("Appearance", "Light or dark colors in every window."),
                pick_list(
                    [Appearance::MatchMacos, Appearance::Light, Appearance::Dark],
                    Some(settings.appearance),
                    Message::Appearance
                )
            ),])
        ),
        style::card(
            title("Captions"),
            rows([
                style::pair(
                    labeled(
                        "Caption style",
                        "Simple: only confirmed words, so they come a little later.\n\
                 Traditional: words that can still change are gray.\n\
                 Vivid: names, big moments and times in color."
                    ),
                    pick_list(
                        [
                            CaptionStyle::Simple,
                            CaptionStyle::Traditional,
                            CaptionStyle::Vivid
                        ],
                        Some(settings.caption_style),
                        Message::CaptionStyle
                    )
                ),
                style::pair(
                    labeled(
                        "Name colors",
                        "For Vivid. Club colors change if the two clubs look alike."
                    ),
                    colors
                ),
            ])
        ),
        style::card(
            title("Clearing"),
            rows([
                style::pair(
                    labeled(
                        "Clear captions automatically",
                        "Old captions are only hidden. Turn this off to see them all."
                    ),
                    toggler(settings.clear_captions).on_toggle(Message::ClearCaptions)
                ),
                style::pair(
                    labeled(
                        "Clear every",
                        "Corrected English and Korean follow when they are ready."
                    ),
                    every
                ),
            ])
        ),
        restore(SettingsPage::Appearance, app),
    ]
    .spacing(16)
    .max_width(PAGE_WIDTH)
    .into()
}

fn general(app: &App) -> Element<'_, Message> {
    column![
        text("General").size(17).font(style::BOLD),
        style::card(
            title("Quitting"),
            rows([style::pair(
                labeled(
                    "Ask before quitting during a session",
                    "When off, the app stops the session and quits at once."
                ),
                toggler(app.settings.ask_before_quitting).on_toggle(Message::AskBeforeQuitting)
            ),])
        ),
        omlx(app),
        highlightly(app),
        style::card(
            title("Logs"),
            rows([style::pair(
                labeled(
                    "Log files",
                    "Kept for one day. They never hold captions or keys."
                ),
                button("Show in Finder")
                    .style(style::outlined(false))
                    .on_press(Message::ShowLogs)
            ),])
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
    style::card(helped(app, "Highlightly", Topic::Highlightly), body).into()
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
        shell::fixed(app.draft.host)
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
    style::card(helped(app, "oMLX", Topic::Omlx), body).into()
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
        shell::fixed(chosen)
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
        style::card(
            helped(app, "Model", Topic::NameChecking),
            model_choice(
                app,
                labeled(
                    "Name checking model",
                    "Finds misheard names. Pick a model that can chat."
                ),
                &app.settings.name_checking.model,
                app.text_models.as_deref(),
                Message::NameModel,
            )
        ),
        restore(SettingsPage::NameChecking, app),
    ]
    .spacing(16)
    .max_width(PAGE_WIDTH)
    .into()
}

/// One of the values a setting can have, with its name.
#[derive(Debug, Clone, PartialEq)]
struct Named<T>(T, String);

impl<T> fmt::Display for Named<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.1)
    }
}

/// A list of values, or only the chosen one if it cannot change now.
fn choice<'a, T: Clone + PartialEq + 'a>(
    can_change: bool,
    values: &[T],
    chosen: T,
    name: fn(&T) -> String,
    message: impl Fn(T) -> Message + 'a,
) -> Element<'a, Message> {
    if !can_change {
        return shell::fixed(name(&chosen));
    }
    let named = |value: &T| Named(value.clone(), name(value));
    let values: Vec<_> = values.iter().map(named).collect();
    let chosen = Some(named(&chosen));
    pick_list(values, chosen, move |Named(value, _)| message(value)).into()
}

fn changed<T>(app: &App, change: fn(&mut Translation, T)) -> impl Fn(T) -> Message + use<T> {
    let chosen = app.settings.translation.clone();
    move |value| {
        let mut changed = chosen.clone();
        change(&mut changed, value);
        Message::Translation(changed)
    }
}

fn translate(app: &App) -> Element<'_, Message> {
    let chosen = &app.settings.translation;
    let can_change = !app.is_running();
    // Sampling has no effect at temperature 0.
    let can_sample = can_change && chosen.temperature > 0.0;
    let state = match &app.text_models {
        None => "Not checked yet",
        Some(models) if models.iter().any(|id| id == TRANSLATION_MODEL) => "Ready",
        Some(_) => "Missing. Add it to oMLX.",
    };
    let decimal = |value: &f64| value.to_string();
    column![
        text("Translate").size(17).font(style::BOLD),
        fixed_note(app),
        style::card(
            helped(app, "Translation", Topic::KoreanTranslation),
            rows([
                style::pair(labeled("Translation model", TRANSLATION_MODEL), text(state)),
                style::pair(
                    labeled(
                        "Earlier captions sent",
                        "They help the model understand who and what is meant."
                    ),
                    choice(
                        can_change,
                        &CONTEXT_CAPTIONS.map(|count| count as u32),
                        chosen.context_captions as u32,
                        u32::to_string,
                        changed(app, |t, count| t.context_captions = count as usize),
                    )
                ),
                style::pair(
                    labeled("Longest reply", "A longer translation is not shown."),
                    choice(
                        can_change,
                        &MOST_TOKENS,
                        chosen.max_tokens,
                        |count| format!("{count} tokens"),
                        changed(app, |t, count| t.max_tokens = count),
                    )
                ),
            ])
        ),
        style::card(
            helped(app, "Word choice", Topic::Sampling),
            rows([
                style::pair(
                    labeled(
                        "Temperature",
                        "0 always gives the same Korean for the same English."
                    ),
                    choice(
                        can_change,
                        &TEMPERATURES,
                        chosen.temperature,
                        decimal,
                        changed(app, |t, value| t.temperature = value),
                    )
                ),
                style::pair(
                    labeled(
                        "Top-p",
                        "Leaves out unlikely words. No effect at temperature 0."
                    ),
                    choice(
                        can_sample,
                        &TOP_PS,
                        chosen.top_p,
                        decimal,
                        changed(app, |t, value| t.top_p = value),
                    )
                ),
                style::pair(
                    labeled(
                        "Top-k",
                        "How many words the model picks from. No effect at temperature 0."
                    ),
                    choice(
                        can_sample,
                        &TOP_KS,
                        chosen.top_k,
                        |count| if *count == 0 {
                            "Off".into()
                        } else {
                            count.to_string()
                        },
                        changed(app, |t, count| t.top_k = count),
                    )
                ),
                style::pair(
                    labeled(
                        "Repetition penalty",
                        "Above 1, the model repeats itself less."
                    ),
                    choice(
                        can_change,
                        &REPETITION_PENALTIES,
                        chosen.repetition_penalty,
                        decimal,
                        changed(app, |t, value| t.repetition_penalty = value),
                    )
                ),
            ])
        ),
        restore(SettingsPage::Translate, app),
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
        [shell::fixed(window), shell::fixed(interval)]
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
        style::card(
            title("Model"),
            model_choice(
                app,
                labeled("Transcription model", "Turns speech into English text."),
                &chosen.model,
                app.models.as_deref(),
                Message::Model,
            )
        ),
        style::card(
            helped(app, "Requests", Topic::Requests),
            rows([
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
            ])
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
            settings.ask_before_quitting = first.ask_before_quitting;
            settings.omlx = first.omlx;
        }
        SettingsPage::Appearance => {
            settings.appearance = first.appearance;
            settings.caption_style = first.caption_style;
            settings.name_colors = first.name_colors;
            settings.clear_captions = first.clear_captions;
            settings.clear_seconds = first.clear_seconds;
        }
        SettingsPage::Transcribe => settings.transcription = first.transcription,
        SettingsPage::NameChecking => settings.name_checking.model = first.name_checking.model,
        SettingsPage::Translate => settings.translation = first.translation,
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
    fn each_page_restores_only_its_own_settings() {
        let changed = Settings {
            appearance: Appearance::Dark,
            caption_style: CaptionStyle::Vivid,
            name_colors: NameColors::Club,
            clear_captions: false,
            clear_seconds: 30,
            caption_size: 30,
            ask_before_quitting: false,
            ..Settings::default()
        };
        let mut settings = changed.clone();
        restored(SettingsPage::General, &mut settings);
        let expected = Settings {
            ask_before_quitting: true,
            ..changed.clone()
        };
        assert_eq!(settings, expected);
        let mut settings = changed;
        restored(SettingsPage::Appearance, &mut settings);
        let expected = Settings {
            caption_size: 30,
            ask_before_quitting: false,
            ..Settings::default()
        };
        assert_eq!(settings, expected);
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
