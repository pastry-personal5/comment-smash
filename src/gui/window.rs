use crate::{
    capture::Source,
    correct,
    live::{self, Update},
    phrase::{DEFAULT_SENSITIVITY, SENSITIVITY},
};
use iced::{
    Alignment, Color, Element, Length, Size, Task, Theme, event,
    futures::stream,
    keyboard::{self, Key, key::Named},
    widget::{
        Space, button, column, container, opaque, operation, pane_grid,
        pane_grid::{Axis, Configuration, PaneGrid},
        pick_list, responsive, row,
        scrollable::{self, Anchor, Scrollbar},
        slider, stack, text, toggler,
    },
};
use serde::Deserialize;
use std::sync::{
    Arc,
    atomic::{AtomicU8, Ordering},
};
use tokio::sync::{mpsc, oneshot};

const FIXTURE: &str = include_str!(
    "../../data/epl-0000/input-text/tottenham-hotspur-vs-brighton-and-hove-albion.yaml"
);

/// Shared by every column so one operation scrolls them all.
const COLUMNS_ID: &str = "columns";
const SPLITTER_WIDTH: f32 = 6.0;
/// Narrower columns scroll sideways instead of wrapping lines further.
const MIN_LINE_WIDTH: f32 = 420.0;

pub fn run() -> iced::Result {
    iced::application(Window::new, Window::update, Window::view)
        .title("Comment Smash")
        .theme(Theme::Dark)
        .window_size((1500.0, 900.0))
        .subscription(|window| {
            if window.model_picker_open {
                event::listen_with(|event, _, _| match event {
                    iced::Event::Keyboard(keyboard::Event::KeyPressed {
                        key: Key::Named(Named::Escape),
                        ..
                    }) => Some(Message::CloseModelPicker),
                    _ => None,
                })
            } else {
                iced::Subscription::none()
            }
        })
        .run()
}

#[derive(Deserialize)]
struct Fixture {
    teams: Teams,
}

#[derive(Deserialize)]
struct Teams {
    home: Team,
    away: Team,
}

#[derive(Deserialize)]
struct Team {
    name: String,
    spoken_names: Vec<String>,
    manager: String,
    starting_xi: Vec<String>,
    substitutes: Vec<String>,
}

impl Fixture {
    fn names(&self) -> Arc<[String]> {
        [&self.teams.home, &self.teams.away]
            .into_iter()
            .flat_map(|team| {
                [&team.name, &team.manager]
                    .into_iter()
                    .chain(&team.spoken_names)
                    .chain(&team.starting_xi)
                    .chain(&team.substitutes)
            })
            .cloned()
            .collect()
    }
}

struct Window {
    fixture: Fixture,
    source: Source,
    model: String,
    model_picker_open: bool,
    model_catalog: ModelCatalog,
    session: Option<Session>,
    status: String,
    captions: Vec<Caption>,
    columns: pane_grid::State<Column>,
    correct: bool,
    /// Shared with the running session, so changes apply at once.
    sensitivity: Arc<AtomicU8>,
    correction_error: Option<String>,
    /// Identifies the captions a pending correction belongs to.
    session_number: u64,
}

enum ModelCatalog {
    NotLoaded,
    Loading,
    Loaded(Result<Vec<String>, String>),
}

#[derive(Clone, Copy)]
enum Column {
    Transcript,
    Corrected,
    Empty,
}

struct Caption {
    original: String,
    correction: Correction,
    /// Carries on the previous caption's sentence.
    joins: bool,
}

enum Correction {
    Skipped,
    Pending,
    Ready(String),
}

#[derive(Debug, PartialEq, Eq)]
enum Line {
    Text(String),
    Transcribing,
    Correcting,
}

struct Session {
    stop: Option<oneshot::Sender<()>>,
    transcribing: bool,
}

#[derive(Debug, Clone)]
enum Message {
    Source(Source),
    OpenModelPicker,
    CloseModelPicker,
    ModelsLoaded(Result<Vec<String>, String>),
    SelectModel(String),
    Start,
    Stop,
    Received(Update),
    Correct(bool),
    Sensitivity(u8),
    Resize(pane_grid::ResizeEvent),
    Corrected {
        session_number: u64,
        index: usize,
        result: Result<String, String>,
    },
}

impl Caption {
    fn text(&self) -> &str {
        match &self.correction {
            Correction::Ready(text) => text,
            Correction::Pending | Correction::Skipped => &self.original,
        }
    }
}

impl Window {
    fn new() -> Self {
        Self {
            fixture: serde_yaml::from_str(FIXTURE).expect("valid bundled fixture YAML"),
            source: Source::default(),
            model: live::DEFAULT_MODEL.into(),
            model_picker_open: false,
            model_catalog: ModelCatalog::NotLoaded,
            session: None,
            status: "Ready".into(),
            captions: Vec::new(),
            columns: pane_grid::State::with_configuration(Configuration::Split {
                axis: Axis::Vertical,
                ratio: 1.0 / 3.0,
                a: Box::new(Configuration::Pane(Column::Transcript)),
                b: Box::new(Configuration::Split {
                    axis: Axis::Vertical,
                    ratio: 0.5,
                    a: Box::new(Configuration::Pane(Column::Corrected)),
                    b: Box::new(Configuration::Pane(Column::Empty)),
                }),
            }),
            correct: false,
            sensitivity: Arc::new(AtomicU8::new(DEFAULT_SENSITIVITY)),
            correction_error: None,
            session_number: 0,
        }
    }

    fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Source(source) => {
                if self.session.is_none() && self.source != source {
                    self.source = source;
                    self.status = "Ready".into();
                }
            }
            Message::OpenModelPicker if self.session.is_none() => {
                self.model_picker_open = true;
                if !matches!(self.model_catalog, ModelCatalog::Loading) {
                    self.model_catalog = ModelCatalog::Loading;
                    return Task::perform(live::list_models(), Message::ModelsLoaded);
                }
            }
            Message::CloseModelPicker => self.model_picker_open = false,
            Message::ModelsLoaded(result) => self.model_catalog = ModelCatalog::Loaded(result),
            Message::SelectModel(model) => {
                if self.model_picker_open
                    && self.session.is_none()
                    && let ModelCatalog::Loaded(Ok(models)) = &self.model_catalog
                    && models.contains(&model)
                {
                    self.status = "Ready".into();
                    self.model = model;
                    self.model_picker_open = false;
                }
            }
            Message::Start if self.session.is_none() && !self.model_picker_open => {
                let (stop, stop_rx) = oneshot::channel();
                let (updates_tx, updates) = mpsc::unbounded_channel();
                let source = self.source;
                let model = self.model.clone();
                let sensitivity = self.sensitivity.clone();
                self.session = Some(Session {
                    stop: Some(stop),
                    transcribing: false,
                });
                self.captions.clear();
                self.correction_error = None;
                self.session_number += 1;
                self.status = "Connecting to oMLX…".into();
                // Offsets count from the anchored end, so zero resumes following new text.
                let follow = operation::snap_to(
                    COLUMNS_ID,
                    scrollable::RelativeOffset {
                        x: None,
                        y: Some(0.0),
                    },
                );
                let run = async move {
                    let result =
                        live::run(source, model, sensitivity, stop_rx, updates_tx.clone()).await;
                    let _ = updates_tx.send(Update::Finished(result));
                };
                // The window redraws on every message, so wait for updates instead of polling.
                let updates = stream::unfold(updates, |mut updates| async {
                    updates.recv().await.map(|update| (update, updates))
                });
                return Task::batch([
                    follow,
                    Task::future(run).discard(),
                    Task::run(updates, Message::Received),
                ]);
            }
            Message::Stop => {
                if let Some(session) = &mut self.session
                    && let Some(stop) = session.stop.take()
                {
                    let _ = stop.send(());
                    self.status = "Stopping and finalizing captions…".into();
                }
            }
            Message::Received(update) => return self.receive(update),
            Message::Correct(on) => {
                self.correct = on;
                self.correction_error = None;
            }
            Message::Sensitivity(value) => self.sensitivity.store(value, Ordering::Relaxed),
            Message::Corrected {
                session_number,
                index,
                result,
            } if session_number == self.session_number => match result {
                Ok(text) => {
                    if let Some(caption) = self.captions.get_mut(index) {
                        caption.correction = Correction::Ready(text);
                    }
                    self.correction_error = None;
                }
                Err(error) => {
                    // Keep the second column complete when a correction fails.
                    if let Some(caption) = self.captions.get_mut(index) {
                        caption.correction = Correction::Ready(caption.original.clone());
                    }
                    self.correction_error = Some(error);
                }
            },
            Message::Corrected { .. } => {}
            Message::Resize(event) => self.columns.resize(event.split, event.ratio),
            Message::OpenModelPicker | Message::Start => {}
        }
        Task::none()
    }

    fn receive(&mut self, update: Update) -> Task<Message> {
        match update {
            Update::Listening => {
                if self.session.as_ref().is_some_and(|s| s.stop.is_some()) {
                    self.status = "Listening".into();
                }
            }
            Update::Transcribing => {
                if let Some(session) = &mut self.session {
                    session.transcribing = true;
                }
            }
            Update::Transcribed { text, joins } => {
                if let Some(session) = &mut self.session {
                    session.transcribing = false;
                }
                if text.is_empty() {
                    return Task::none();
                }
                let previous = self.captions.last();
                let previous = previous.map_or("", Caption::text).to_owned();
                let index = self.captions.len();
                self.captions.push(Caption {
                    original: text.clone(),
                    correction: if self.correct {
                        Correction::Pending
                    } else {
                        Correction::Skipped
                    },
                    joins,
                });
                if self.correct {
                    let session_number = self.session_number;
                    return Task::perform(
                        correct::run(self.fixture.names(), previous, text),
                        move |result| Message::Corrected {
                            session_number,
                            index,
                            result,
                        },
                    );
                }
            }
            Update::Finished(result) => {
                self.session = None;
                self.status = match result {
                    Ok(()) => "Stopped".into(),
                    Err(error) => error,
                };
            }
        }
        Task::none()
    }

    fn lines(&self, column: Column) -> Vec<Line> {
        let mut lines = Vec::new();
        let mut previous_shown = false;
        for caption in &self.captions {
            let text = match column {
                Column::Transcript => Some(caption.original.as_str()),
                Column::Corrected if self.correct => match &caption.correction {
                    Correction::Ready(text) => Some(text.as_str()),
                    Correction::Pending => {
                        if !matches!(lines.last(), Some(Line::Correcting)) {
                            lines.push(Line::Correcting);
                        }
                        None
                    }
                    Correction::Skipped => None,
                },
                Column::Corrected | Column::Empty => None,
            };
            if let Some(text) = text.map(str::trim) {
                match lines.last_mut() {
                    Some(Line::Text(line)) if caption.joins && previous_shown => {
                        line.truncate(line.trim_end_matches(['.', '?', '!', '…']).len());
                        line.push(' ');
                        line.push_str(&match_first_capital(text, &caption.original));
                    }
                    _ => lines.push(Line::Text(text.to_owned())),
                }
            }
            previous_shown = text.is_some();
        }
        if matches!(column, Column::Transcript)
            && self.session.as_ref().is_some_and(|s| s.transcribing)
        {
            lines.push(Line::Transcribing);
        }
        lines
    }

    fn view(&self) -> Element<'_, Message> {
        let status = match &self.correction_error {
            Some(error) => format!("{} · Correction unavailable: {error}", self.status),
            None => self.status.clone(),
        };
        let sensitivity = self.sensitivity.load(Ordering::Relaxed);
        let source_picker: Element<'_, Message> = if self.session.is_none() {
            pick_list(
                [Source::Microphone, Source::SystemAudio],
                Some(self.source),
                Message::Source,
            )
            .width(145)
            .into()
        } else {
            container(text(self.source.to_string()))
                .padding([5, 10])
                .width(145)
                .into()
        };
        let controls = row![
            row![text("Audio source"), source_picker]
                .spacing(8)
                .align_y(Alignment::Center),
            button("Transcription model")
                .on_press_maybe(self.session.is_none().then_some(Message::OpenModelPicker)),
            button("Start").on_press_maybe(self.session.is_none().then_some(Message::Start)),
            button("Stop").on_press_maybe(
                self.session
                    .as_ref()
                    .is_some_and(|session| session.stop.is_some())
                    .then_some(Message::Stop),
            ),
            toggler(self.correct)
                .label("Correct transcription")
                .on_toggle(Message::Correct),
            text("Sensitivity"),
            slider(SENSITIVITY, sensitivity, Message::Sensitivity)
                .default(DEFAULT_SENSITIVITY)
                .width(140),
            text(sensitivity).width(20),
            text(status).size(15).width(Length::Fill),
        ]
        .spacing(16)
        .align_y(Alignment::Center);

        let columns = PaneGrid::new(&self.columns, |_, &column, _| {
            responsive(move |size| scrolling_lines(self.lines(column), size)).into()
        })
        .spacing(SPLITTER_WIDTH)
        .min_size(120)
        .on_resize(4, Message::Resize);

        let content = column![
            controls,
            // The background shows between the columns as the splitters.
            container(columns)
                .height(Length::Fill)
                .style(|theme: &Theme| theme.extended_palette().primary.weak.color.into()),
        ]
        .spacing(16)
        .padding(24);
        let view = stack![content];
        if self.model_picker_open {
            view.push(self.model_picker()).into()
        } else {
            view.into()
        }
    }

    fn model_picker(&self) -> Element<'_, Message> {
        let models: Element<'_, Message> = match &self.model_catalog {
            ModelCatalog::NotLoaded | ModelCatalog::Loading => text("Loading models…").into(),
            ModelCatalog::Loaded(Err(error)) => text(error).into(),
            ModelCatalog::Loaded(Ok(models)) if models.is_empty() => {
                text("oMLX reports no speech-to-text models.").into()
            }
            ModelCatalog::Loaded(Ok(models)) => {
                let choices = models.iter().map(|model| {
                    button(text(model))
                        .width(Length::Fill)
                        .style(if model == &self.model {
                            button::primary
                        } else {
                            button::secondary
                        })
                        .on_press_with(|| Message::SelectModel(model.clone()))
                        .into()
                });
                container(scrollable::Scrollable::new(column(choices).spacing(6)))
                    .max_height(340)
                    .into()
            }
        };
        let panel = container(
            column![
                text("Transcription model").size(24),
                text(format!("Using {}", self.model)).size(15),
                models,
                row![
                    button("Refresh").on_press_maybe(
                        (!matches!(self.model_catalog, ModelCatalog::Loading))
                            .then_some(Message::OpenModelPicker),
                    ),
                    Space::new().width(Length::Fill),
                    button("Close").on_press(Message::CloseModelPicker),
                ]
                .spacing(10)
            ]
            .spacing(16),
        )
        .width(Length::Fill)
        .max_width(520)
        .padding(24)
        .style(container::rounded_box);

        opaque(
            container(panel)
                .center_x(Length::Fill)
                .center_y(Length::Fill)
                .padding(24)
                .style(|_| Color::from_rgba(0.0, 0.0, 0.0, 0.65).into()),
        )
    }
}

/// Undoes a capital that correction gave the unchanged first word of a continued sentence.
fn match_first_capital(text: &str, original: &str) -> String {
    let first = |text: &str| text.split_whitespace().next().unwrap_or("").to_owned();
    let (word, wanted) = (first(text), first(original));
    if wanted.starts_with(char::is_lowercase) && correct::fold(&word) == correct::fold(&wanted) {
        word.to_lowercase() + &text[word.len()..]
    } else {
        text.to_owned()
    }
}

fn scrolling_lines(lines: Vec<Line>, size: Size) -> Element<'static, Message> {
    let lines = lines.into_iter().map(|line| match line {
        Line::Text(line) => text(line).size(22).width(Length::Fill).into(),
        Line::Transcribing => activity_marker("Transcribing…"),
        Line::Correcting => activity_marker("Correcting…"),
    });
    // Iced hides a scrollbar when the content fits, so keep the content one pixel larger.
    let content = row![
        column(lines).spacing(10).padding(16),
        Space::new().height(size.height + 1.0),
    ]
    .width((size.width + 1.0).max(MIN_LINE_WIDTH));
    let bar = Scrollbar::new;
    container(
        scrollable::Scrollable::with_direction(
            content,
            scrollable::Direction::Both {
                vertical: bar().anchor(Anchor::End),
                horizontal: bar(),
            },
        )
        .id(COLUMNS_ID)
        .width(Length::Fill)
        .height(Length::Fill),
    )
    .style(|theme: &Theme| theme.extended_palette().background.weakest.color.into())
    .into()
}

fn activity_marker(label: &'static str) -> Element<'static, Message> {
    container(text(label).size(14))
        .padding([4, 10])
        .style(|theme: &Theme| {
            let background = theme.extended_palette().background.weak;
            container::Style {
                background: Some(background.color.into()),
                text_color: Some(background.text),
                ..container::rounded_box(theme)
            }
        })
        .into()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(text: &str) -> Line {
        Line::Text(text.into())
    }

    #[test]
    fn selects_a_discovered_model_between_sessions() {
        let mut window = Window::new();
        assert_eq!(window.model, live::DEFAULT_MODEL);

        let _ = window.update(Message::OpenModelPicker);
        assert!(window.model_picker_open);
        let _ = window.update(Message::Start);
        assert!(window.session.is_none());
        let _ = window.update(Message::ModelsLoaded(Ok(vec!["other-asr".into()])));
        let _ = window.update(Message::SelectModel("missing".into()));
        assert_eq!(window.model, live::DEFAULT_MODEL);
        let _ = window.update(Message::SelectModel("other-asr".into()));
        assert_eq!(window.model, "other-asr");
        assert!(!window.model_picker_open);

        let _ = window.update(Message::Start);
        assert!(window.session.is_some());
        let _ = window.update(Message::OpenModelPicker);
        assert!(!window.model_picker_open);
    }

    #[test]
    fn switches_audio_sources_between_sessions() {
        let mut window = Window::new();
        assert_eq!(window.source, Source::Microphone);

        let _ = window.update(Message::Source(Source::SystemAudio));
        assert_eq!(window.source, Source::SystemAudio);

        let (stop, _stop_rx) = oneshot::channel();
        window.session = Some(Session {
            stop: Some(stop),
            transcribing: false,
        });
        let _ = window.update(Message::Source(Source::Microphone));
        let _ = window.update(Message::Stop);
        let _ = window.update(Message::Source(Source::Microphone));
        assert_eq!(window.source, Source::SystemAudio);

        let _ = window.update(Message::Received(Update::Finished(Ok(()))));
        let _ = window.update(Message::Source(Source::Microphone));
        assert_eq!(window.source, Source::Microphone);
    }

    #[test]
    fn transcription_marker_is_replaced_by_text_or_removed_when_work_ends() {
        let mut window = Window::new();
        let _ = window.update(Message::Start);
        let _ = window.receive(Update::Listening);
        assert!(window.lines(Column::Transcript).is_empty());

        let _ = window.receive(Update::Transcribing);
        assert_eq!(window.lines(Column::Transcript), [Line::Transcribing]);
        let _ = window.receive(Update::Transcribed {
            text: "First caption.".into(),
            joins: false,
        });
        assert_eq!(window.lines(Column::Transcript), [line("First caption.")]);

        let _ = window.receive(Update::Transcribing);
        assert_eq!(
            window.lines(Column::Transcript),
            [line("First caption."), Line::Transcribing]
        );
        let _ = window.receive(Update::Transcribed {
            text: String::new(),
            joins: false,
        });
        assert_eq!(window.lines(Column::Transcript), [line("First caption.")]);

        let _ = window.receive(Update::Transcribing);
        let _ = window.update(Message::Stop);
        assert_eq!(
            window.lines(Column::Transcript),
            [line("First caption."), Line::Transcribing]
        );
        let _ = window.receive(Update::Finished(Err("offline".into())));
        assert_eq!(window.lines(Column::Transcript), [line("First caption.")]);
    }

    #[test]
    fn second_column_shows_corrections_only_while_switched_on() {
        let mut window = Window::new();
        assert!(!window.correct);
        assert!(
            window
                .fixture
                .names()
                .iter()
                .any(|name| name == "Bart Verbruggen")
        );
        let corrected = |session_number, result| Message::Corrected {
            session_number,
            index: 0,
            result,
        };
        let _ = window.update(Message::Correct(true));
        let _ = window.receive(Update::Transcribed {
            text: "Bart Verbruggan saves.".into(),
            joins: false,
        });
        assert_eq!(window.lines(Column::Corrected), [Line::Correcting]);
        let _ = window.update(Message::Correct(false));
        assert!(window.lines(Column::Corrected).is_empty());
        let _ = window.update(Message::Correct(true));
        assert_eq!(window.lines(Column::Corrected), [Line::Correcting]);
        let _ = window.update(corrected(7, Ok("Stale.".into())));
        assert_eq!(window.lines(Column::Corrected), [Line::Correcting]);
        let _ = window.update(corrected(0, Err("offline".into())));
        assert_eq!(
            window.lines(Column::Corrected),
            [line("Bart Verbruggan saves.")]
        );
        assert!(window.correction_error.is_some());
        let _ = window.update(corrected(0, Ok("Bart Verbruggen saves.".into())));
        assert_eq!(
            window.lines(Column::Corrected),
            [line("Bart Verbruggen saves.")]
        );
        assert_eq!(
            window.lines(Column::Transcript),
            [line("Bart Verbruggan saves.")]
        );
        assert!(window.lines(Column::Empty).is_empty());
        let _ = window.update(Message::Correct(false));
        assert!(window.lines(Column::Corrected).is_empty());
    }

    #[test]
    fn a_continued_sentence_stays_on_one_line() {
        let caption = |original: &str, corrected: &str, joins| Caption {
            original: original.into(),
            correction: Correction::Ready(corrected.into()),
            joins,
        };
        let mut window = Window::new();
        window.correct = true;
        window.captions = vec![
            caption(
                "towards the byline where he.",
                "The byline where he…",
                false,
            ),
            caption("cuts it back for Bümo.", "Cuts it back for Mbeumo.", true),
            caption("A goal.", "A goal!", false),
        ];
        assert_eq!(
            window.lines(Column::Transcript),
            [
                line("towards the byline where he cuts it back for Bümo."),
                line("A goal.")
            ]
        );
        assert_eq!(
            window.lines(Column::Corrected),
            [
                line("The byline where he cuts it back for Mbeumo."),
                line("A goal!")
            ]
        );
        window.captions[0].correction = Correction::Pending;
        assert_eq!(
            window.lines(Column::Corrected),
            [
                Line::Correcting,
                line("Cuts it back for Mbeumo."),
                line("A goal!")
            ]
        );
        window.captions[1].correction = Correction::Pending;
        assert_eq!(
            window.lines(Column::Corrected),
            [Line::Correcting, line("A goal!")]
        );
    }

    #[tokio::test]
    #[ignore = "needs the local oMLX server and its API key"]
    async fn corrects_a_caption_through_omlx() {
        let roster = Window::new().fixture.names();
        let caption = " Omar Marmoosh shoots, but Bart Verbruggan makes the save.";
        assert_eq!(
            correct::run(roster, String::new(), caption.into()).await,
            Ok("Omar Marmoush shoots, but Bart Verbruggen makes the save.".into())
        );
    }
}
