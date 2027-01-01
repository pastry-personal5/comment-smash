//! The Recordings screen: the list, the player, the captions and the details.

use std::time::Duration;

use iced::widget::scrollable::AbsoluteOffset;
use iced::widget::{
    Column, Id, Space, button, center, column, container, mouse_area, operation::scroll_to, row,
    scrollable, slider, text,
};
use iced::{Alignment, Element, Fill, Task, padding};
use jiff::Zoned;

use super::{App, Dialog, Message, Screen, elapsed, measure, style};
use crate::app::recordings::{About, Contents, Entry, Trouble};
use crate::app::settings::KoreanMode;
use crate::domain::recording::{Line, NameCheck, Translated, spoken};

pub const DELETE_WIDTH: f32 = 460.0;
const LIST_WIDTH: f32 = 340.0;
const CAPTIONS_ID: Id = Id::new("recorded-captions");

/// What the screen shows.
#[derive(Default)]
pub struct Shelf {
    /// `None` until the disk was read.
    list: Option<Vec<Entry>>,
    selected: Option<String>,
    /// Of the selected one. `None` until its files were read.
    contents: Option<Box<Contents>>,
    /// Of the selected one, once it was opened in the player.
    length: Option<Duration>,
    position: Duration,
    pub is_playing: bool,
    /// The line that is highlighted.
    spoken: Option<usize>,
    /// What could not be done.
    trouble: Option<&'static str>,
}

#[derive(Debug, Clone)]
pub enum Event {
    Listed(Vec<Entry>),
    Select(String),
    Read(String, Box<Contents>),
    PlayOrPause,
    /// To a number of seconds.
    Seek(f32),
    /// To a time in milliseconds.
    Jump(u64),
    /// Time has passed while playing.
    Moved,
    Show,
    Delete,
    Deleted(bool),
}

impl Shelf {
    fn entry(&self) -> Option<&Entry> {
        let selected = self.selected.as_ref()?;
        let mut list = self.list.iter().flatten();
        list.find(|entry| entry.row.folder == *selected)
    }

    fn lines(&self) -> Option<&[Line]> {
        self.contents.as_ref()?.lines.as_deref()
    }
}

impl App {
    /// Reads the folders again.
    pub(super) fn list_recordings(&self) -> Task<Message> {
        let library = self.services.library.clone();
        let list = async move {
            let list = tokio::task::spawn_blocking(move || library.list()).await;
            Event::Listed(list.unwrap_or_default())
        };
        Task::perform(list, Message::Recordings)
    }

    pub(super) fn pause_recording(&mut self) {
        self.services.player.pause();
        self.shelf.is_playing = false;
    }

    fn select_recording(&mut self, folder: Option<String>) -> Task<Message> {
        self.services.player.close();
        self.shelf = Shelf {
            list: self.shelf.list.take(),
            selected: folder,
            ..Shelf::default()
        };
        self.read_recording()
    }

    fn read_recording(&self) -> Task<Message> {
        let Some(folder) = self.shelf.selected.clone() else {
            return Task::none();
        };
        let library = self.services.library.clone();
        let read = async move {
            let name = folder.clone();
            let read = tokio::task::spawn_blocking(move || library.read(&name)).await;
            let nothing = Contents {
                about: None,
                lines: None,
            };
            Event::Read(folder, Box::new(read.unwrap_or(nothing)))
        };
        Task::perform(read, Message::Recordings)
    }

    /// Whether the audio of the selected recording can be heard now.
    fn can_play(&self) -> bool {
        let has_audio = self.shelf.entry().is_some_and(|entry| entry.has_audio);
        has_audio && !self.is_running()
    }

    fn open_player(&mut self) -> bool {
        if !self.can_play() {
            return false;
        }
        if self.shelf.length.is_none() {
            let folder = self.shelf.selected.as_deref().unwrap_or_default();
            let path = self.services.library.audio(folder);
            self.shelf.length = path.and_then(|path| self.services.player.open(&path));
        }
        let is_open = self.shelf.length.is_some();
        self.shelf.trouble = (!is_open).then_some("macOS cannot play this audio file.");
        is_open
    }

    fn seek_recording(&mut self, to: Duration) -> Task<Message> {
        if !self.open_player() {
            return Task::none();
        }
        self.services.player.seek(to);
        self.shelf.position = to;
        self.follow_spoken()
    }

    /// Highlights the caption being spoken, and scrolls to it if it is another one.
    fn follow_spoken(&mut self) -> Task<Message> {
        let at = self.shelf.position.as_millis() as u64;
        let now = self.shelf.lines().and_then(|lines| spoken(lines, at));
        if now == self.shelf.spoken {
            return Task::none();
        }
        self.shelf.spoken = now;
        now.map_or_else(Task::none, |index| {
            measure::centering_offset(CAPTIONS_ID, line_id(index))
                .then(|(y, _)| scroll_to(CAPTIONS_ID, AbsoluteOffset { x: 0.0, y }))
        })
    }

    pub(super) fn recordings(&mut self, event: Event) -> Task<Message> {
        match event {
            Event::Listed(list) => {
                self.shelf.list = Some(list);
                if self.shelf.entry().is_none() {
                    let first = self.shelf.list.iter().flatten().next();
                    let first = first.map(|entry| entry.row.folder.clone());
                    return self.select_recording(first);
                }
                return self.read_recording();
            }
            Event::Select(folder) if self.shelf.selected.as_ref() == Some(&folder) => {}
            Event::Select(folder) => return self.select_recording(Some(folder)),
            Event::Read(folder, contents) => {
                if self.shelf.selected.as_ref() == Some(&folder) {
                    self.shelf.contents = Some(contents);
                }
            }
            Event::PlayOrPause if self.shelf.is_playing => self.pause_recording(),
            Event::PlayOrPause => {
                if self.open_player() {
                    self.shelf.is_playing = self.services.player.play();
                    if !self.shelf.is_playing {
                        self.shelf.trouble = Some("macOS could not start the playback.");
                    }
                    return self.follow_spoken();
                }
            }
            Event::Seek(seconds) => {
                return self.seek_recording(Duration::from_secs_f32(seconds.max(0.0)));
            }
            Event::Jump(millis) => return self.seek_recording(Duration::from_millis(millis)),
            Event::Moved => {
                // At the end, the player goes back to the start.
                self.shelf.is_playing = self.services.player.is_playing();
                self.shelf.position = self.services.player.position();
                return self.follow_spoken();
            }
            Event::Show => {
                if let Some(folder) = self.shelf.selected.clone() {
                    let library = self.services.library.clone();
                    return Task::future(async move { library.show(&folder) }).discard();
                }
            }
            Event::Delete => {
                self.dialogs.retain(|open| *open != Dialog::DeleteRecording);
                let Some(folder) = self.shelf.selected.clone() else {
                    return Task::none();
                };
                self.services.player.close();
                (self.shelf.is_playing, self.shelf.length) = (false, None);
                let library = self.services.library.clone();
                let delete = async move {
                    let delete = move || library.delete(&folder).is_ok();
                    let deleted = tokio::task::spawn_blocking(delete).await;
                    Event::Deleted(deleted.unwrap_or(false))
                };
                return Task::perform(delete, Message::Recordings);
            }
            Event::Deleted(deleted) => {
                let trouble = "The recording could not be moved to the Trash.";
                self.shelf.trouble = (!deleted).then_some(trouble);
                return self.list_recordings();
            }
        }
        Task::none()
    }

    pub(super) fn shows_recordings(&self) -> bool {
        self.screen == Screen::Recordings
    }
}

/// What to say when a recording stopped early.
pub fn stopped(trouble: Trouble) -> String {
    let why = match trouble {
        Trouble::DiskFull => "the disk is full",
        Trouble::NotWritten => "its files could not be written",
        Trouble::TooSlow => "the disk is too slow",
    };
    format!(
        "Recording stopped, because {why}. Captions carry on. To try again, turn Record off and on."
    )
}

fn line_id(index: usize) -> Id {
    Id::from(format!("recorded-{index}"))
}

fn title(name: &str) -> Element<'_, Message> {
    text(name).size(15).font(style::BOLD).into()
}

fn note<'a>(message: impl text::IntoFragment<'a>) -> Element<'a, Message> {
    text(message).style(style::muted).into()
}

fn time(started: &Zoned) -> String {
    started.strftime("%a %-d %b %Y, %H:%M").to_string()
}

fn name(entry: &Entry) -> String {
    let clubs = entry.row.clubs.as_ref();
    clubs.map_or("No match".into(), |[home, away]| format!("{home} – {away}"))
}

/// As Finder counts.
fn size(bytes: u64) -> String {
    match bytes {
        0..1_000_000 => format!("{} KB", bytes.div_ceil(1000)),
        1_000_000..1_000_000_000 => format!("{} MB", bytes / 1_000_000),
        _ => format!("{:.1} GB", bytes as f64 / 1e9),
    }
}

pub fn view(app: &App) -> Element<'_, Message> {
    let page: Element<'_, Message> = match app.shelf.entry() {
        Some(entry) => column![player(app, entry), captions(app), details(app, entry),]
            .spacing(12)
            .into(),
        None => Space::new().width(Fill).into(),
    };
    row![container(list(app)).width(LIST_WIDTH), page]
        .spacing(12)
        .padding(16)
        .into()
}

fn list(app: &App) -> Element<'_, Message> {
    let empty = |message| center(note(message)).height(Fill).into();
    let content: Element<'_, Message> = match app.shelf.list.as_deref() {
        None => empty("Loading…"),
        Some([]) => {
            empty("No recordings yet. Turn on Record in the toolbar or in Match setup, then Start.")
        }
        Some(list) => {
            let rows = list.iter().map(|entry| item(app, entry));
            scrollable(Column::with_children(rows).spacing(4))
                .spacing(4)
                .height(Fill)
                .into()
        }
    };
    let total: u64 = app.shelf.list.iter().flatten().map(|one| one.bytes).sum();
    let heading = style::pair(title("Recordings"), note(size(total)));
    style::card(heading, content).height(Fill).into()
}

fn item<'a>(app: &'a App, entry: &'a Entry) -> Element<'a, Message> {
    let folder = &entry.row.folder;
    let length = entry.row.length_ms;
    let length = length.map_or("–".into(), |ms| elapsed((ms / 1000) as u32));
    let about = if app.recorder.folder.as_ref() == Some(folder) {
        "Recording".into()
    } else if !entry.has_folder {
        format!("{length} · Missing")
    } else if !entry.has_audio {
        format!("{length} · Audio missing")
    } else {
        format!("{length} · {}", size(entry.bytes))
    };
    let content = column![
        text(name(entry)),
        text(time(&entry.row.started)).size(12).style(style::muted),
        text(about).size(12).style(style::muted),
    ]
    .spacing(2);
    button(content)
        .width(Fill)
        .padding([8, 10])
        .style(style::choice(app.shelf.selected.as_ref() == Some(folder)))
        .on_press(Message::Recordings(Event::Select(folder.clone())))
        .into()
}

fn player<'a>(app: &'a App, entry: &'a Entry) -> Element<'a, Message> {
    let shelf = &app.shelf;
    let heading = style::pair(
        text(name(entry)).size(15).font(style::BOLD),
        note(time(&entry.row.started)),
    );
    let why_not = if !entry.has_folder {
        Some("The files of this recording are missing.")
    } else if !entry.has_audio {
        Some("The audio file is missing. The captions can still be read.")
    } else if app.is_running() {
        Some("Can play after Stop. During a session, the app would caption this sound too.")
    } else {
        None
    };
    let controls: Element<'_, Message> = match why_not {
        Some(why) => note(why),
        None => {
            let saved = Duration::from_millis(entry.row.length_ms.unwrap_or(0));
            let length = shelf.length.unwrap_or(saved).as_secs_f32();
            let at = shelf.position.as_secs_f32().min(length);
            let times = format!("{} / {}", elapsed(at as u32), elapsed(length as u32));
            let name = if shelf.is_playing { "Pause" } else { "Play" };
            row![
                button(text(name).center())
                    .width(70)
                    .on_press(Message::Recordings(Event::PlayOrPause)),
                slider(0.0..=length.max(0.1), at, |to| {
                    Message::Recordings(Event::Seek(to))
                })
                .step(0.1_f32),
                text(times),
            ]
            .spacing(12)
            .align_y(Alignment::Center)
            .into()
        }
    };
    let trouble = shelf.trouble.map(|why| text(why).style(text::danger));
    style::card(heading, column![controls, trouble].spacing(8)).into()
}

fn captions(app: &App) -> Element<'_, Message> {
    let Some(contents) = &app.shelf.contents else {
        return style::card(title("Captions"), note("Loading…"))
            .height(Fill)
            .into();
    };
    let lines = match contents.lines.as_deref() {
        None => Err("The captions file is missing or unreadable."),
        Some([]) => Err("No captions."),
        Some(lines) => Ok(lines),
    };
    let lines = match lines {
        Ok(lines) => lines,
        Err(why) => {
            return style::card(title("Captions"), center(note(why)))
                .height(Fill)
                .into();
        }
    };
    // One column for each language, never mixed.
    let has_corrected = lines.iter().any(|line| line.name_check.is_some());
    let has_korean = lines.iter().any(|line| line.translation.is_some());
    let heading = |name| text(name).font(style::BOLD).width(Fill);
    let headings = row![
        Space::new().width(TIME_WIDTH),
        heading("English"),
        has_corrected.then(|| heading("Corrected English")),
        has_korean.then(|| heading("Korean")),
    ]
    .spacing(12)
    .padding(padding::horizontal(6).right(20));
    let can_play = app.can_play();
    let rows = lines.iter().enumerate().map(|(index, line)| {
        let time = text(elapsed((line.start_ms / 1000) as u32)).style(style::muted);
        let english = cell(&line.english, (!line.confirmed).then_some("Not confirmed"));
        let corrected = has_corrected.then(|| {
            let words = line.corrected.as_ref().unwrap_or(&line.english);
            cell(words, line.name_check.and_then(check_note))
        });
        let korean = has_korean.then(|| match &line.korean {
            Some(korean) => cell(korean, None),
            None => cell("", line.translation.and_then(korean_note)),
        });
        let row = row![time.width(TIME_WIDTH), english, corrected, korean].spacing(12);
        let row = container(row).id(line_id(index)).padding([4, 6]);
        let is_spoken = app.shelf.spoken == Some(index);
        let row = if is_spoken {
            row.style(style::highlighted)
        } else {
            row
        };
        if can_play {
            let jump = Message::Recordings(Event::Jump(line.start_ms));
            mouse_area(row).on_press(jump).into()
        } else {
            row.into()
        }
    });
    let list = scrollable(Column::with_children(rows).padding(padding::right(14)))
        .id(CAPTIONS_ID)
        .width(Fill)
        .height(Fill);
    let body = column![headings, list].spacing(6);
    style::card(title("Captions"), body).height(Fill).into()
}

const TIME_WIDTH: f32 = 56.0;

fn cell<'a>(words: &'a str, note: Option<&'static str>) -> Element<'a, Message> {
    let note = note.map(|note| text(note).size(12).style(style::muted));
    let words = (!words.is_empty()).then(|| text(words));
    column![words, note].width(Fill).into()
}

fn check_note(check: NameCheck) -> Option<&'static str> {
    match check {
        NameCheck::Kept | NameCheck::Corrected => None,
        NameCheck::Waiting | NameCheck::NotChecked => Some("Not checked"),
        NameCheck::NotConfirmed => Some("Not confirmed"),
    }
}

fn korean_note(translation: Translated) -> Option<&'static str> {
    match translation {
        Translated::Done => None,
        Translated::Waiting | Translated::Unavailable => Some("Translation unavailable"),
        Translated::NotConfirmed => Some("Not confirmed"),
    }
}

fn details<'a>(app: &'a App, entry: &'a Entry) -> Element<'a, Message> {
    let about = app.shelf.contents.as_ref().map(|all| all.about.as_ref());
    let facts: Element<'_, Message> = match about {
        None => note("Loading…"),
        Some(None) => note("The metadata file is missing or unreadable."),
        Some(Some(about)) => facts(about),
    };
    let is_open = app.recorder.open.contains(&entry.row.folder);
    let can_show = entry.has_folder.then_some(Message::Recordings(Event::Show));
    let can_delete = (!is_open).then_some(Message::Open(Dialog::DeleteRecording));
    let buttons = row![
        button("Show in Finder")
            .style(style::outlined(false))
            .on_press_maybe(can_show),
        button("Delete…")
            .style(style::outlined(false))
            .on_press_maybe(can_delete),
    ]
    .spacing(8);
    style::card(title("Details"), column![facts, buttons].spacing(10)).into()
}

fn facts(about: &About) -> Element<'_, Message> {
    let korean = about.translation.as_ref();
    let korean = korean.map_or("Off".into(), |korean| {
        let mode: KoreanMode = korean.mode;
        format!("{mode}, {}", korean.model)
    });
    let source = if about.is_replay {
        "Replayed file".into()
    } else {
        about.audio_source.to_string()
    };
    let fact = |name, value: String| {
        let name = text(name).style(style::muted).width(150);
        row![name, text(value)].into()
    };
    let window = about.transcription.window_seconds;
    Column::with_children([
        fact("Audio source", source),
        fact(
            "Transcription",
            format!("{}, {window} s window", about.transcription.model),
        ),
        fact(
            "Name checking",
            about.name_checking.clone().unwrap_or("Off".into()),
        ),
        fact("Korean translation", korean),
    ])
    .spacing(4)
    .into()
}

/// Asks before a recording is deleted.
pub fn delete(app: &App) -> Element<'_, Message> {
    let entry = app.shelf.entry();
    let (question, about, action) = if entry.is_some_and(|entry| !entry.has_folder) {
        (
            "Remove this recording from the list?",
            "Its files are already gone.",
            "Remove",
        )
    } else {
        (
            "Move this recording to the Trash?",
            "Its audio, captions and details go with it. Finder can put the folder back until the Trash is emptied.",
            "Move to Trash",
        )
    };
    let which = entry.map(|entry| format!("{}, {}", name(entry), time(&entry.row.started)));
    column![
        text(question).size(17).font(style::BOLD),
        which.map(text),
        note(about),
        row![
            Space::new().width(Fill),
            button("Cancel")
                .style(style::outlined(false))
                .on_press(Message::CloseDialog),
            button(action)
                .style(button::danger)
                .on_press(Message::Recordings(Event::Delete)),
        ]
        .spacing(8),
    ]
    .spacing(14)
    .into()
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use crate::app::recordings::tests::about;
    use crate::app::recordings::{Library, Player, Recording, Row};
    use crate::domain::session::{Outcome, State};
    use crate::ui::tests::{app, reach, send};
    use std::cell::Cell;
    use std::path::{Path, PathBuf};
    use std::rc::Rc;

    /// Has no recordings.
    pub struct Disk;

    impl Library for Disk {
        fn list(&self) -> Vec<Entry> {
            Vec::new()
        }

        fn read(&self, _: &str) -> Contents {
            unreachable!()
        }

        fn audio(&self, folder: &str) -> Option<PathBuf> {
            Some(folder.into())
        }

        fn show(&self, _: &str) {}

        fn delete(&self, _: &str) -> std::io::Result<()> {
            Ok(())
        }
    }

    /// A minute of any file.
    #[derive(Default)]
    pub struct Deck {
        plays: Cell<bool>,
        at: Cell<Duration>,
    }

    impl Player for Deck {
        fn open(&self, path: &Path) -> Option<Duration> {
            (path != Path::new("broken")).then_some(Duration::from_secs(60))
        }

        fn play(&self) -> bool {
            self.plays.set(true);
            true
        }

        fn pause(&self) {
            self.plays.set(false);
        }

        fn seek(&self, to: Duration) {
            self.at.set(to);
        }

        fn position(&self) -> Duration {
            self.at.get()
        }

        fn is_playing(&self) -> bool {
            self.plays.get()
        }

        fn close(&self) {
            self.plays.set(false);
            self.at.set(Duration::ZERO);
        }
    }

    fn entry(folder: &str, has_folder: bool, has_audio: bool) -> Entry {
        Entry {
            row: Row {
                folder: folder.into(),
                started: "2027-01-01T20:05:00+09:00[Asia/Seoul]".parse().unwrap(),
                clubs: Some(["Hull City".into(), "Liverpool".into()]),
                length_ms: Some(60_000),
            },
            bytes: 2_000_000,
            has_folder,
            has_audio,
        }
    }

    fn lines(count: u64) -> Vec<Line> {
        let line = |index| Line {
            start_ms: index * 5000,
            confirmed: true,
            english: format!("Caption {index} is about as long as most of them are in a match."),
            name_check: Some(NameCheck::Kept),
            translation: Some(Translated::Done),
            korean: Some(format!(
                "자막 {index}번은 경기 중 대부분의 자막만큼 깁니다."
            )),
            ..Line::default()
        };
        (0..count).map(line).collect()
    }

    /// Shows recordings with these names, the first one selected.
    fn with(entries: Vec<Entry>) -> (App, Rc<Deck>) {
        let mut app = app();
        let deck = Rc::new(Deck::default());
        app.services.player = deck.clone();
        send(&mut app, [Message::Show(Screen::Recordings)]);
        let first = entries[0].row.folder.clone();
        let contents = Contents {
            about: Some(about()),
            lines: Some(lines(10)),
        };
        send(
            &mut app,
            [Event::Listed(entries), Event::Read(first, contents.into())].map(Message::Recordings),
        );
        (app, deck)
    }

    fn event(app: &mut App, event: Event) {
        send(app, [Message::Recordings(event)]);
    }

    #[test]
    fn playing_follows_the_captions_and_ends_at_the_start() {
        let (mut app, deck) = with(vec![entry("one", true, true)]);
        event(&mut app, Event::PlayOrPause);
        assert!(app.shelf.is_playing);
        assert_eq!(app.shelf.spoken, Some(0));
        deck.at.set(Duration::from_millis(12_000));
        event(&mut app, Event::Moved);
        assert_eq!(app.shelf.spoken, Some(2));
        event(&mut app, Event::Jump(20_000));
        assert_eq!(app.shelf.spoken, Some(4));
        assert_eq!(deck.at.get(), Duration::from_secs(20));
        event(&mut app, Event::PlayOrPause);
        assert!(!deck.plays.get());
        event(&mut app, Event::Seek(31.0));
        assert_eq!((app.shelf.spoken, deck.plays.get()), (Some(6), false));
        event(&mut app, Event::PlayOrPause);
        // The end of the file.
        deck.close();
        event(&mut app, Event::Moved);
        assert!(!app.shelf.is_playing && app.shelf.position == Duration::ZERO);
    }

    #[tokio::test]
    async fn a_session_and_another_screen_stop_the_playback() {
        let (mut app, deck) = with(vec![entry("one", true, true)]);
        event(&mut app, Event::PlayOrPause);
        send(&mut app, [Message::Show(Screen::Status)]);
        assert!(!deck.plays.get() && !app.shelf.is_playing);
        send(&mut app, [Message::Show(Screen::Recordings)]);
        event(&mut app, Event::PlayOrPause);
        send(&mut app, [Message::StartOrStop]);
        assert!(!deck.plays.get() && app.is_running());
        event(&mut app, Event::PlayOrPause);
        event(&mut app, Event::Jump(5000));
        assert!(!deck.plays.get() && deck.at.get() == Duration::ZERO);
        reach(&mut app, State::Ended(Outcome::Stopped));
        event(&mut app, Event::PlayOrPause);
        assert!(deck.plays.get());
    }

    #[test]
    fn missing_and_broken_files_do_not_play() {
        let all = vec![
            entry("no audio", true, false),
            entry("gone", false, false),
            entry("broken", true, true),
        ];
        let (mut app, deck) = with(all);
        for folder in ["no audio", "gone", "broken"] {
            event(&mut app, Event::Select(folder.into()));
            event(&mut app, Event::PlayOrPause);
            assert!(!deck.plays.get(), "{folder}");
            let _ = view(&app);
        }
        assert!(app.shelf.trouble.is_some());
    }

    #[test]
    fn a_late_answer_about_another_recording_is_ignored() {
        let all = vec![entry("one", true, true), entry("two", true, true)];
        let (mut app, _deck) = with(all.clone());
        event(&mut app, Event::Select("two".into()));
        let contents = Contents {
            about: None,
            lines: Some(lines(1)),
        };
        event(&mut app, Event::Read("one".into(), contents.into()));
        assert!(app.shelf.contents.is_none());
        // After the selected one is deleted, the first one is shown.
        event(&mut app, Event::Listed(all[..1].to_vec()));
        assert_eq!(app.shelf.selected.as_deref(), Some("one"));
        event(&mut app, Event::Listed(Vec::new()));
        assert_eq!(app.shelf.selected, None);
        let _ = view(&app);
    }

    #[test]
    fn delete_asks_first() {
        let (mut app, _deck) = with(vec![entry("one", true, true)]);
        send(&mut app, [Message::Open(Dialog::DeleteRecording)]);
        assert_eq!(app.dialog(), Some(Dialog::DeleteRecording));
        send(&mut app, [Message::CloseDialog]);
        assert_eq!((app.dialog(), app.shows_recordings()), (None, true));
        send(&mut app, [Message::Open(Dialog::DeleteRecording)]);
        event(&mut app, Event::Delete);
        assert_eq!(app.dialog(), None);
        event(&mut app, Event::Deleted(false));
        assert!(app.shelf.trouble.is_some());
    }

    #[tokio::test]
    async fn the_switch_reaches_the_session() {
        let mut app = app();
        send(&mut app, [Message::StartOrStop]);
        let is_on = |app: &App| app.session.as_ref().unwrap().record.borrow().is_some();
        assert!(!is_on(&app));
        send(&mut app, [Message::Record(true)]);
        assert!(is_on(&app) && app.settings.record);
        send(&mut app, [Message::Record(false)]);
        assert!(!is_on(&app));
        reach(&mut app, State::Ended(Outcome::Stopped));
        send(&mut app, [Message::Record(true), Message::StartOrStop]);
        assert!(is_on(&app));
        let state = Recording {
            trouble: Some(Trouble::DiskFull),
            ..Recording::default()
        };
        send(&mut app, [Message::Recorder(state)]);
        assert!(app.recorder.trouble.is_some());
    }
}
