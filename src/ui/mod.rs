//! The main window, its panels and the floating panels.

mod info;
mod measure;
mod panels;
mod quit;
mod sample;
mod shell;
mod status;
mod style;
mod workspace;

use std::cell::Cell;
use std::collections::HashMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use iced::futures::stream;
use iced::keyboard::{self, Key, key::Named};
use iced::theme::Mode;
use iced::widget::Id;
use iced::widget::operation::{scroll_to, snap_to_end};
use iced::widget::scrollable::AbsoluteOffset;
use iced::{Element, Point, Rectangle, Size, Subscription, Task, event, mouse, time, window};

use tokio::sync::oneshot;

use crate::app::session::Sessions;
use crate::app::settings::{Settings, SettingsStore};
use crate::app::status::{ServiceStatus, Status};
use crate::domain::session::{AudioSource, Failure, Snapshot, State};
use info::{InfoItem, InfoTab};
use style::Display;
use workspace::{Layout, Panel, Workspace};

const MAIN_SIZE: Size = Size::new(1500.0, 900.0);
/// Fits the toolbar in one row during a session.
const MAIN_MIN_SIZE: Size = Size::new(1200.0, 700.0);
const FLOATING_SIZE: Size = Size::new(640.0, 420.0);
const FLOATING_MIN_SIZE: Size = Size::new(320.0, 200.0);
const CHECK_SERVICE_EVERY: Duration = Duration::from_secs(5);
const DRAG_THRESHOLD: f32 = 10.0;
const CAPTION_SIZES: std::ops::RangeInclusive<u32> = 14..=36;

/// `before_quit` also runs when macOS ends the app without returning from here.
pub fn run(
    store: Arc<dyn SettingsStore>,
    sessions: Arc<Sessions>,
    status: Status,
    before_quit: fn(),
) -> iced::Result {
    quit::set_before_quit(before_quit);
    // Iced could start an app more than once, but never does for a daemon.
    let status = Cell::new(Some(status));
    iced::daemon(
        move || {
            let status = status.take().expect("the app starts once");
            App::boot(store.clone(), sessions.clone(), status)
        },
        App::update,
        App::view,
    )
    .title(App::title)
    .theme(|app: &App, _: window::Id| style::theme(app.display.mode))
    .subscription(App::subscription)
    .settings(iced::Settings {
        default_font: style::REGULAR,
        default_text_size: 14.into(),
        ..iced::Settings::default()
    })
    .run()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Screen {
    Transcribe,
    Status,
    Settings,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SettingsPage {
    General,
    KeyboardShortcuts,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum StatusPage {
    Overall,
    Problems,
}

impl std::fmt::Display for AudioSource {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::SystemAudio => "System audio",
            Self::Microphone => "Microphone",
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum KoreanMode {
    Off,
    FromTranscription,
    AfterCorrection,
}

impl std::fmt::Display for KoreanMode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Off => "Off",
            Self::FromTranscription => "From transcription",
            Self::AfterCorrection => "After correction",
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Delay(u32);

impl Delay {
    const ALL: [Self; 7] = [
        Self(0),
        Self(15),
        Self(30),
        Self(45),
        Self(60),
        Self(90),
        Self(120),
    ];
}

impl std::fmt::Display for Delay {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} seconds", self.0)
    }
}

/// Labels with a help button beside them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Topic {
    NameChecking,
    KoreanTranslation,
    MatchInfo,
    InfoDelay,
    WebRequests,
    ResponseTime,
    Speed,
    Omlx,
    Problems,
    ProblemList,
}

/// The newest session. Its options are fixed at Start.
#[derive(Debug)]
struct Session {
    snapshot: Snapshot,
    /// Gone once Stop was pressed.
    stop: Option<oneshot::Sender<()>>,
    listening_since: Option<Instant>,
    /// Seconds of listening.
    elapsed: u32,
    name_checking: bool,
    korean: KoreanMode,
}

impl Session {
    fn is_running(&self) -> bool {
        !matches!(self.snapshot.state, State::Ended(_))
    }
}

/// A panel header held by the pointer. Points are in main window coordinates.
#[derive(Debug, Clone, Copy)]
struct Drag {
    panel: Panel,
    pressed_at: Option<Point>,
    pointer: Point,
    grid: Option<Rectangle>,
    released: bool,
}

impl Drag {
    /// Whether the pointer moved far enough to tell a drag from a click.
    fn is_moving(&self) -> bool {
        self.pressed_at
            .is_some_and(|start| start.distance(self.pointer) >= DRAG_THRESHOLD)
    }

    fn target(&self, layout: Layout) -> Option<usize> {
        self.grid
            .filter(|_| self.is_moving())
            .and_then(|grid| layout.cell_at(grid, self.pointer))
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Popup {
    Help(Topic, Rectangle),
    Layouts(Rectangle),
}

/// Where a caption panel is scrolled to.
#[derive(Debug, Clone, Copy)]
struct Reading {
    following: bool,
    offset: f32,
}

const AT_LATEST: Reading = Reading {
    following: true,
    offset: 0.0,
};

struct App {
    main: window::Id,
    main_size: Size,
    display: Display,
    screen: Screen,
    status_page: StatusPage,
    settings_page: SettingsPage,
    workspace: Workspace,
    floating: HashMap<window::Id, Panel>,
    /// The last position and size of each floating panel.
    frames: [(Option<Point>, Size); 4],
    session: Option<Session>,
    audio_source: AudioSource,
    name_checking: bool,
    korean: KoreanMode,
    match_info: bool,
    delay: Delay,
    caption_size: u32,
    show_times: bool,
    status: Status,
    /// The newest answer about the model service.
    service: Option<Result<ServiceStatus, Failure>>,
    checking_service: bool,
    highlighted: Option<usize>,
    reading: [Reading; 3],
    /// Set while panels are being placed, when Iced reports offsets that are not the viewer's.
    settling: bool,
    drag: Option<Drag>,
    popup: Option<Popup>,
    more_open: bool,
    quit_asked: bool,
    /// The checkbox in the quit question.
    skip_next_time: bool,
    settings: Settings,
    store: Arc<dyn SettingsStore>,
    sessions: Arc<Sessions>,
    info_tab: InfoTab,
    info_item: InfoItem,
}

#[derive(Debug, Clone)]
enum Message {
    Show(Screen),
    ShowStatus(StatusPage),
    ShowSettings(SettingsPage),
    StartOrStop,
    Snapshot(u64, Snapshot),
    AudioSource(AudioSource),
    Toggle(Panel),
    Hide(Panel),
    Float(Panel),
    Dock(Panel),
    MoveToNext(Panel),
    OpenLayouts,
    SetLayout(Layout),
    ResetLayout,
    More(bool),
    NameChecking(bool),
    Korean(KoreanMode),
    MatchInfo(bool),
    Delay(Delay),
    CaptionSize(u32),
    ShowTimes(bool),
    Help(Topic),
    Popup(Popup),
    ClosePopup,
    ClearProblems,
    CheckService,
    Service(Result<ServiceStatus, Failure>),
    PressHeader(Panel),
    GridMeasured(Rectangle),
    PointerMoved(window::Id, Point),
    PointerReleased,
    Scrolled(Panel, f32, f32),
    Settled,
    Latest(Panel),
    Highlight(Panel, usize),
    Centered(Panel, f32, f32),
    InfoTab(InfoTab),
    InfoItem(InfoItem),
    Tick,
    Window(window::Id, window::Event),
    Key(Key, keyboard::Modifiers),
    Mode(Mode),
    Scale(f32),
    AskToQuit,
    SkipNextTime(bool),
    CancelQuit,
    Quit,
    AskBeforeQuitting(bool),
    Saved,
}

fn list_id(panel: Panel) -> Id {
    Id::from(format!("captions-{}", panel as usize))
}

fn caption_id(panel: Panel, index: usize) -> Id {
    Id::from(format!("caption-{}-{index}", panel as usize))
}

fn help_id(topic: Topic) -> Id {
    Id::from(format!("help-{topic:?}"))
}

const GRID_ID: Id = Id::new("grid");
const LAYOUT_ID: Id = Id::new("layout");

impl App {
    fn new(
        main: window::Id,
        store: Arc<dyn SettingsStore>,
        sessions: Arc<Sessions>,
        status: Status,
    ) -> Self {
        Self {
            main,
            main_size: MAIN_SIZE,
            display: Display {
                mode: Mode::Light,
                scale: 2.0,
            },
            screen: Screen::Transcribe,
            status_page: StatusPage::Overall,
            settings_page: SettingsPage::General,
            workspace: Workspace::default(),
            floating: HashMap::new(),
            frames: [(None, FLOATING_SIZE); 4],
            session: None,
            audio_source: AudioSource::SystemAudio,
            name_checking: false,
            korean: KoreanMode::Off,
            match_info: false,
            delay: Delay(60),
            caption_size: 18,
            show_times: true,
            status,
            service: None,
            checking_service: false,
            highlighted: None,
            reading: [AT_LATEST; 3],
            settling: false,
            drag: None,
            popup: None,
            more_open: false,
            quit_asked: false,
            skip_next_time: false,
            settings: store.load(),
            store,
            sessions,
            info_tab: InfoTab::MatchData,
            info_item: InfoItem::Lineups,
        }
    }

    fn boot(
        store: Arc<dyn SettingsStore>,
        sessions: Arc<Sessions>,
        status: Status,
    ) -> (Self, Task<Message>) {
        let (main, open) = window::open(window::Settings {
            size: MAIN_SIZE,
            min_size: Some(MAIN_MIN_SIZE),
            position: window::Position::Centered,
            exit_on_close_request: false,
            ..window::Settings::default()
        });
        let app = Self::new(main, store, sessions, status);
        tracing::info!(
            ask_before_quitting = app.settings.ask_before_quitting,
            "settings in effect"
        );
        let ready = open.then(move |id| window::scale_factor(id).map(Message::Scale));
        (
            app,
            Task::batch([ready, iced::system::theme().map(Message::Mode)]),
        )
    }

    fn title(&self, id: window::Id) -> String {
        self.floating
            .get(&id)
            .map_or("Comment Smash", |panel| panel.name())
            .to_owned()
    }

    fn view(&self, id: window::Id) -> Element<'_, Message> {
        match self.floating.get(&id) {
            Some(panel) => panels::floating(self, *panel),
            None => shell::view(self),
        }
    }

    fn subscription(&self) -> Subscription<Message> {
        let mut all = vec![
            window::events().map(|(id, event)| Message::Window(id, event)),
            keyboard::listen().filter_map(|event| match event {
                keyboard::Event::KeyPressed { key, modifiers, .. } => {
                    Some(Message::Key(key, modifiers))
                }
                _ => None,
            }),
            iced::system::theme_changes().map(Message::Mode),
            event::listen_with(held_pointer),
            Subscription::run(quit::requests).map(|()| Message::AskToQuit),
        ];
        let status_open = self.screen == Screen::Status;
        if self.is_running() || status_open {
            all.push(time::every(Duration::from_secs(1)).map(|_| Message::Tick));
        }
        if status_open {
            all.push(time::every(CHECK_SERVICE_EVERY).map(|_| Message::CheckService));
        }
        Subscription::batch(all)
    }

    fn is_running(&self) -> bool {
        self.session.as_ref().is_some_and(Session::is_running)
    }

    fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Show(screen) => {
                self.screen = screen;
                self.note_problems_seen();
                return Task::batch([self.restore_scroll(), self.check_open_service()]);
            }
            Message::ShowSettings(page) => self.settings_page = page,
            Message::ShowStatus(page) => {
                self.status_page = page;
                self.note_problems_seen();
            }
            Message::StartOrStop => return self.start_or_stop(),
            Message::Snapshot(id, snapshot) => return self.show_snapshot(id, snapshot),
            Message::AudioSource(source) if !self.is_running() => self.audio_source = source,
            Message::Toggle(panel) => {
                if self.workspace.is_visible(panel) {
                    self.workspace.hide(panel);
                } else {
                    self.workspace.show(panel);
                }
                return self.placed();
            }
            Message::Hide(panel) => {
                self.workspace.hide(panel);
                return self.placed();
            }
            Message::Float(panel) => {
                self.workspace.float(panel);
                return self.placed();
            }
            Message::Dock(panel) => {
                self.workspace.dock(panel);
                return self.placed();
            }
            Message::MoveToNext(panel) => {
                self.workspace.move_to_next(panel);
                return self.placed();
            }
            Message::OpenLayouts => {
                return measure::bounds(LAYOUT_ID)
                    .map(|bounds| Message::Popup(Popup::Layouts(bounds)));
            }
            Message::SetLayout(layout) => {
                self.popup = None;
                self.workspace.set_layout(layout);
                return self.placed();
            }
            Message::ResetLayout => {
                self.workspace = Workspace::default();
                return self.placed();
            }
            Message::More(open) => {
                self.more_open = open;
                self.popup = None;
            }
            Message::NameChecking(on) if !self.is_running() => {
                self.name_checking = on;
                self.show_or_hide(Panel::Corrected, on);
                if !on && self.korean == KoreanMode::AfterCorrection {
                    self.korean = KoreanMode::Off;
                    self.show_or_hide(Panel::Korean, false);
                }
                return self.placed();
            }
            Message::Korean(mode) if !self.is_running() => {
                let was_on = self.korean != KoreanMode::Off;
                let on = mode != KoreanMode::Off;
                self.korean = mode;
                if on != was_on {
                    self.show_or_hide(Panel::Korean, on);
                }
                return self.placed();
            }
            // Fixed during a session.
            Message::AudioSource(_) | Message::NameChecking(_) | Message::Korean(_) => {}
            Message::MatchInfo(on) => {
                self.match_info = on;
                self.show_or_hide(Panel::Info, on);
                return self.placed();
            }
            Message::Delay(delay) => self.delay = delay,
            Message::CaptionSize(size) => {
                self.caption_size = size.clamp(*CAPTION_SIZES.start(), *CAPTION_SIZES.end());
                return self.follow();
            }
            Message::ShowTimes(show) => {
                self.show_times = show;
                return self.follow();
            }
            Message::Help(topic) => {
                return measure::bounds(help_id(topic))
                    .map(move |bounds| Message::Popup(Popup::Help(topic, bounds)));
            }
            Message::Popup(popup) => self.popup = Some(popup),
            Message::ClosePopup => self.popup = None,
            Message::ClearProblems => self.status.problems.clear(),
            Message::CheckService => return self.check_service(),
            Message::Service(service) => {
                self.service = Some(service);
                self.checking_service = false;
            }
            Message::PressHeader(panel) => {
                self.drag = Some(Drag {
                    panel,
                    pressed_at: None,
                    pointer: Point::ORIGIN,
                    grid: None,
                    released: false,
                });
                return measure::bounds(GRID_ID).map(Message::GridMeasured);
            }
            Message::GridMeasured(bounds) => {
                if let Some(drag) = &mut self.drag {
                    drag.grid = Some(bounds);
                }
                return self.finish_drag();
            }
            Message::PointerMoved(window, pointer) => {
                if let Some(drag) = self.drag.as_mut().filter(|_| window == self.main) {
                    drag.pressed_at.get_or_insert(pointer);
                    drag.pointer = pointer;
                }
            }
            Message::PointerReleased => {
                if let Some(drag) = &mut self.drag {
                    drag.released = true;
                }
                return self.finish_drag();
            }
            Message::Scrolled(panel, offset, below) => {
                if self.settling {
                    return Task::none();
                }
                let reading = &mut self.reading[panel as usize];
                if below <= 1.0 {
                    reading.following = true;
                } else if offset < reading.offset - 0.5 {
                    // New captions and resizing never reduce the offset, so the viewer scrolled up.
                    reading.following = false;
                }
                reading.offset = offset;
                if reading.following && below > 1.0 {
                    return snap_to_end(list_id(panel));
                }
            }
            Message::Settled => self.settling = false,
            Message::Latest(panel) => {
                self.reading[panel as usize].following = true;
                return snap_to_end(list_id(panel));
            }
            Message::Highlight(panel, index) => {
                if self.highlighted == Some(index) {
                    self.highlighted = None;
                    return Task::none();
                }
                self.highlighted = Some(index);
                return Task::batch(Panel::CAPTIONS.into_iter().filter(|p| *p != panel).map(
                    |other| {
                        measure::centering_offset(list_id(other), caption_id(other, index))
                            .map(move |(offset, largest)| Message::Centered(other, offset, largest))
                    },
                ));
            }
            Message::Centered(panel, offset, largest) => {
                self.reading[panel as usize] = Reading {
                    following: largest - offset <= 1.0,
                    offset,
                };
                return scroll_to(list_id(panel), AbsoluteOffset { x: 0.0, y: offset });
            }
            Message::InfoTab(tab) => self.info_tab = tab,
            Message::InfoItem(item) => self.info_item = item,
            Message::Tick => return self.tick(),
            Message::Window(id, event) => return self.window_event(id, event),
            Message::Key(key, modifiers) => return self.key(&key, modifiers),
            Message::Mode(Mode::Dark) => self.display.mode = Mode::Dark,
            Message::Mode(_) => self.display.mode = Mode::Light,
            Message::Scale(scale) => self.display.scale = scale,
            Message::CancelQuit => self.quit_asked = false,
            Message::AskToQuit => {
                self.quit_asked = true;
                self.skip_next_time = false;
                return Task::batch([
                    window::minimize(self.main, false),
                    window::gain_focus(self.main),
                ]);
            }
            Message::SkipNextTime(skip) => self.skip_next_time = skip,
            Message::Quit => {
                if !self.skip_next_time {
                    return iced::exit();
                }
                self.settings.ask_before_quitting = false;
                return self.save().then(|_| iced::exit());
            }
            Message::AskBeforeQuitting(ask) => {
                self.settings.ask_before_quitting = ask;
                self.update_quit_question();
                return self.save();
            }
            Message::Saved => {}
        }
        Task::none()
    }

    /// Drops the panel once the button is up and the grid is measured, in either order.
    fn finish_drag(&mut self) -> Task<Message> {
        let Some(drag) = self
            .drag
            .take_if(|drag| drag.released && drag.grid.is_some())
        else {
            return Task::none();
        };
        let Some(cell) = drag.target(self.workspace.layout()) else {
            return Task::none();
        };
        self.workspace.move_to(drag.panel, cell);
        self.placed()
    }

    fn start_or_stop(&mut self) -> Task<Message> {
        if let Some(session) = self.session.as_mut().filter(|session| session.is_running()) {
            if let Some(stop) = session.stop.take() {
                let _ = stop.send(());
            }
            return Task::none();
        }
        let started = self.sessions.start(self.audio_source);
        let snapshot = started.snapshots.borrow().clone();
        let id = snapshot.session;
        self.session = Some(Session {
            snapshot,
            stop: Some(started.stop),
            listening_since: None,
            elapsed: 0,
            name_checking: self.name_checking,
            korean: self.korean,
        });
        self.highlighted = None;
        self.reading = [AT_LATEST; 3];
        self.update_quit_question();
        let newest = stream::unfold(started.snapshots, |mut snapshots| async move {
            snapshots.changed().await.ok()?;
            let snapshot = snapshots.borrow_and_update().clone();
            Some((snapshot, snapshots))
        });
        Task::batch([
            Task::future(started.work).discard(),
            Task::run(newest, move |snapshot| Message::Snapshot(id, snapshot)),
        ])
    }

    fn show_snapshot(&mut self, id: u64, snapshot: Snapshot) -> Task<Message> {
        let Some(session) = self
            .session
            .as_mut()
            .filter(|session| session.snapshot.session == id)
        else {
            return Task::none();
        };
        if snapshot.state == State::Listening && session.listening_since.is_none() {
            session.listening_since = Some(Instant::now());
        }
        session.snapshot = snapshot;
        self.update_quit_question();
        // The timer stops with the session, so take in its last reports here.
        self.status.collect();
        self.note_problems_seen();
        self.follow()
    }

    fn must_ask_to_quit(&self) -> bool {
        self.is_running() && self.settings.ask_before_quitting
    }

    fn update_quit_question(&self) {
        quit::set_question(self.must_ask_to_quit());
    }

    /// Saves away from the UI thread. If it fails, the choice still holds for this run.
    fn save(&self) -> Task<Message> {
        let (store, settings) = (self.store.clone(), self.settings);
        Task::perform(async move { settings.save_to(&*store) }, |()| {
            Message::Saved
        })
    }

    fn tick(&mut self) -> Task<Message> {
        self.status.collect();
        self.note_problems_seen();
        if let Some(session) = &mut self.session
            && let Some(since) = session.listening_since
            && session.is_running()
        {
            session.elapsed = since.elapsed().as_secs() as u32;
        }
        self.follow()
    }

    fn check_open_service(&mut self) -> Task<Message> {
        if self.screen == Screen::Status {
            self.check_service()
        } else {
            Task::none()
        }
    }

    /// Asks the model service how it is, one request at a time.
    fn check_service(&mut self) -> Task<Message> {
        if std::mem::replace(&mut self.checking_service, true) {
            return Task::none();
        }
        Task::perform(self.status.service.status(), Message::Service)
    }

    fn note_problems_seen(&mut self) {
        if self.screen == Screen::Status && self.status_page == StatusPage::Problems {
            self.status.problems.new = 0;
        }
    }

    fn show_or_hide(&mut self, panel: Panel, show: bool) {
        if show {
            self.workspace.show(panel);
        } else {
            self.workspace.hide(panel);
        }
    }

    /// Opens and closes windows to match the workspace after a panel changed place.
    fn placed(&mut self) -> Task<Message> {
        let mut tasks = Vec::new();
        for panel in Panel::ALL {
            let open = self.floating.iter().find(|(_, p)| **p == panel);
            match (open.map(|(id, _)| *id), self.workspace.is_floating(panel)) {
                (Some(id), false) => {
                    self.floating.remove(&id);
                    tasks.push(window::close(id));
                }
                (None, true) => {
                    let (position, size) = self.frames[panel as usize];
                    let (id, open) = window::open(window::Settings {
                        size,
                        min_size: Some(FLOATING_MIN_SIZE),
                        position: position
                            .map_or(window::Position::Default, window::Position::Specific),
                        ..window::Settings::default()
                    });
                    self.floating.insert(id, panel);
                    tasks.push(open.discard());
                }
                _ => {}
            }
        }
        tasks.push(self.restore_scroll());
        Task::batch(tasks)
    }

    /// Puts every caption panel back where the viewer was, because Iced forgets it on a move.
    fn restore_scroll(&mut self) -> Task<Message> {
        self.settling = true;
        let scrolls = Panel::CAPTIONS.into_iter().map(|panel| {
            let Reading { following, offset } = self.reading[panel as usize];
            if following {
                snap_to_end(list_id(panel))
            } else {
                scroll_to(list_id(panel), AbsoluteOffset { x: 0.0, y: offset })
            }
        });
        Task::batch(scrolls).chain(Task::done(Message::Settled))
    }

    /// Keeps panels at their newest caption unless the viewer scrolled up.
    fn follow(&self) -> Task<Message> {
        Task::batch(
            Panel::CAPTIONS
                .into_iter()
                .filter(|panel| self.reading[*panel as usize].following)
                .map(|panel| snap_to_end(list_id(panel))),
        )
    }

    fn window_event(&mut self, id: window::Id, event: window::Event) -> Task<Message> {
        if id == self.main {
            match event {
                window::Event::Resized(size) => self.main_size = size,
                window::Event::Rescaled(scale) => self.display.scale = scale,
                window::Event::Opened { .. } => quit::install(),
                window::Event::CloseRequested if self.must_ask_to_quit() => {
                    return self.update(Message::AskToQuit);
                }
                window::Event::CloseRequested => return iced::exit(),
                _ => {}
            }
            return Task::none();
        }
        let Some(panel) = self.floating.get(&id).copied() else {
            return Task::none();
        };
        let frame = &mut self.frames[panel as usize];
        match event {
            window::Event::Opened { position, size } => {
                *frame = (position.or(frame.0), size);
                self.restore_scroll()
            }
            window::Event::Moved(position) => {
                frame.0 = Some(position);
                Task::none()
            }
            window::Event::Resized(size) => {
                frame.1 = size;
                Task::none()
            }
            window::Event::Closed => {
                self.floating.remove(&id);
                self.workspace.hide(panel);
                Task::none()
            }
            _ => Task::none(),
        }
    }

    fn key(&mut self, key: &Key, modifiers: keyboard::Modifiers) -> Task<Message> {
        if *key == Key::Named(Named::Escape) {
            if self.drag.take().is_none() && self.popup.take().is_none() {
                if self.quit_asked {
                    self.quit_asked = false;
                } else {
                    self.more_open = false;
                }
            }
            return Task::none();
        }
        let Key::Character(character) = key else {
            return Task::none();
        };
        if !modifiers.command() || self.quit_asked {
            return Task::none();
        }
        let message = match character.as_str() {
            "r" => Message::StartOrStop,
            "1" if modifiers.alt() => Message::Toggle(Panel::English),
            "2" if modifiers.alt() => Message::Toggle(Panel::Corrected),
            "3" if modifiers.alt() => Message::Toggle(Panel::Korean),
            "4" if modifiers.alt() => Message::Toggle(Panel::Info),
            "1" => Message::Show(Screen::Transcribe),
            "2" => Message::Show(Screen::Status),
            "+" | "=" => Message::CaptionSize(self.caption_size + 2),
            "-" => Message::CaptionSize(self.caption_size - 2),
            "," => Message::Show(Screen::Settings),
            _ => return Task::none(),
        };
        self.update(message)
    }
}

/// Reports the pointer while the left button is down. It listens all the time, because a
/// subscription that starts with the drag would miss a quick movement or release.
fn held_pointer(event: iced::Event, _: event::Status, window: window::Id) -> Option<Message> {
    static HELD: AtomicBool = AtomicBool::new(false);
    let iced::Event::Mouse(event) = event else {
        return None;
    };
    match event {
        mouse::Event::ButtonPressed(mouse::Button::Left) => {
            HELD.store(true, Ordering::Relaxed);
            None
        }
        mouse::Event::ButtonReleased(mouse::Button::Left) => {
            HELD.store(false, Ordering::Relaxed);
            Some(Message::PointerReleased)
        }
        mouse::Event::CursorMoved { position } if HELD.load(Ordering::Relaxed) => {
            Some(Message::PointerMoved(window, position))
        }
        _ => None,
    }
}

/// Formats seconds as `m:ss`, or `h:mm:ss` from an hour.
fn elapsed(seconds: u32) -> String {
    let (hours, minutes, seconds) = (seconds / 3600, seconds / 60 % 60, seconds % 60);
    if hours > 0 {
        format!("{hours}:{minutes:02}:{seconds:02}")
    } else {
        format!("{minutes}:{seconds:02}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::session::{AudioInput, AudioInputs, Pending, Recognition, Recognizer};
    use crate::app::status::ModelService;
    use crate::domain::session::Outcome;
    use crate::domain::status::Problem;

    #[derive(Debug)]
    struct Unsaved(Settings);

    impl SettingsStore for Unsaved {
        fn load(&self) -> Settings {
            self.0
        }

        fn save(&self, _: Settings) -> std::io::Result<()> {
            Ok(())
        }
    }

    fn app() -> App {
        let sessions = Sessions::new(Arc::new(Nothing), Arc::new(Nothing));
        let store = Arc::new(Unsaved(Settings::default()));
        App::new(
            window::Id::unique(),
            store,
            Arc::new(sessions),
            Status::new(Arc::new(Nothing)).0,
        )
    }

    /// A session that never leaves Starting by itself.
    struct Nothing;

    impl AudioInputs for Nothing {
        fn open(&self, _: AudioSource) -> Pending<Result<AudioInput, Failure>> {
            Box::pin(std::future::pending())
        }
    }

    impl Recognizer for Nothing {
        fn check(&self) -> Pending<Result<(), Failure>> {
            Box::pin(std::future::pending())
        }

        fn start(&self, _: u64) -> Recognition {
            unreachable!()
        }
    }

    impl ModelService for Nothing {
        fn status(&self) -> Pending<Result<ServiceStatus, Failure>> {
            Box::pin(std::future::pending())
        }
    }

    fn reach(app: &mut App, state: State) {
        let mut snapshot = app.session.as_ref().unwrap().snapshot.clone();
        snapshot.state = state;
        send(app, [Message::Snapshot(snapshot.session, snapshot)]);
    }

    fn send(app: &mut App, messages: impl IntoIterator<Item = Message>) {
        for message in messages {
            let _ = app.update(message);
        }
    }

    fn press(app: &mut App, key: Key, modifiers: keyboard::Modifiers) {
        send(app, [Message::Key(key, modifiers)]);
    }

    fn drag_english_right(app: &mut App) {
        let grid = Rectangle::new(Point::new(160.0, 50.0), Size::new(1200.0, 800.0));
        let main = app.main;
        send(
            app,
            [
                Message::PressHeader(Panel::English),
                Message::GridMeasured(grid),
                Message::PointerMoved(main, Point::new(200.0, 60.0)),
                Message::PointerMoved(main, Point::new(1000.0, 400.0)),
            ],
        );
    }

    #[test]
    fn features_show_and_hide_their_panels() {
        let mut app = app();
        send(
            &mut app,
            [
                Message::NameChecking(true),
                Message::Korean(KoreanMode::AfterCorrection),
            ],
        );
        assert!(app.workspace.is_visible(Panel::Corrected));
        assert!(app.workspace.is_visible(Panel::Korean));
        send(&mut app, [Message::NameChecking(false)]);
        assert_eq!(app.korean, KoreanMode::Off);
        assert!(!app.workspace.is_visible(Panel::Corrected));
        assert!(!app.workspace.is_visible(Panel::Korean));
    }

    #[test]
    fn session_settings_are_fixed_until_stop() {
        let mut app = app();
        send(
            &mut app,
            [
                Message::StartOrStop,
                Message::NameChecking(true),
                Message::Korean(KoreanMode::FromTranscription),
                Message::AudioSource(AudioSource::Microphone),
                Message::MatchInfo(true),
            ],
        );
        assert!(!app.name_checking);
        assert_eq!(app.korean, KoreanMode::Off);
        assert_eq!(app.audio_source, AudioSource::SystemAudio);
        assert!(app.match_info);
        reach(&mut app, State::Listening);
        send(
            &mut app,
            [Message::StartOrStop, Message::NameChecking(true)],
        );
        assert!(!app.name_checking, "still finishing");
        reach(&mut app, State::Ended(Outcome::Stopped));
        send(&mut app, [Message::NameChecking(true)]);
        assert!(app.name_checking);
    }

    #[test]
    fn a_snapshot_of_an_earlier_session_is_ignored() {
        let mut app = app();
        send(&mut app, [Message::StartOrStop]);
        let mut old = app.session.as_ref().unwrap().snapshot.clone();
        old.state = State::Listening;
        reach(&mut app, State::Ended(Outcome::Cancelled));
        send(&mut app, [Message::StartOrStop]);
        send(&mut app, [Message::Snapshot(old.session, old)]);
        let session = app.session.as_ref().unwrap();
        assert_eq!(session.snapshot.state, State::Starting);
    }

    #[test]
    fn dropping_a_header_moves_it_and_escape_cancels() {
        let mut app = app();
        send(&mut app, [Message::Toggle(Panel::Korean)]);
        drag_english_right(&mut app);
        press(
            &mut app,
            Key::Named(Named::Escape),
            keyboard::Modifiers::empty(),
        );
        send(&mut app, [Message::PointerReleased]);
        assert_eq!(app.workspace.cell_of(Panel::English), Some(0));
        drag_english_right(&mut app);
        send(&mut app, [Message::PointerReleased]);
        assert_eq!(app.workspace.cell_of(Panel::English), Some(1));
        assert_eq!(app.workspace.cell_of(Panel::Korean), Some(0));
    }

    #[test]
    fn a_short_movement_is_a_click() {
        let drag = Drag {
            panel: Panel::English,
            pressed_at: Some(Point::new(10.0, 10.0)),
            pointer: Point::new(18.0, 10.0),
            grid: Some(Rectangle::with_size(Size::new(100.0, 100.0))),
            released: false,
        };
        assert_eq!(drag.target(Layout::Single), None);
    }

    #[test]
    fn closing_during_a_session_asks_first() {
        let mut app = app();
        let main = app.main;
        send(
            &mut app,
            [
                Message::StartOrStop,
                Message::Window(main, window::Event::CloseRequested),
            ],
        );
        assert!(app.quit_asked);
        send(&mut app, [Message::CancelQuit]);
        assert!(!app.quit_asked && app.is_running());
    }

    #[test]
    fn the_checkbox_counts_only_with_stop_and_quit() {
        let mut app = app();
        send(
            &mut app,
            [
                Message::StartOrStop,
                Message::AskToQuit,
                Message::SkipNextTime(true),
                Message::CancelQuit,
            ],
        );
        assert!(app.must_ask_to_quit());
        send(&mut app, [Message::AskToQuit]);
        assert!(!app.skip_next_time);
        send(&mut app, [Message::SkipNextTime(true), Message::Quit]);
        assert!(!app.must_ask_to_quit());
        send(&mut app, [Message::AskBeforeQuitting(true)]);
        assert!(app.must_ask_to_quit());
    }

    #[test]
    fn a_closed_window_hides_its_panel_and_reopens_in_place() {
        let mut app = app();
        send(&mut app, [Message::Float(Panel::English)]);
        let id = *app.floating.keys().next().unwrap();
        let place = Point::new(40.0, 60.0);
        send(
            &mut app,
            [
                Message::Window(id, window::Event::Moved(place)),
                Message::Window(id, window::Event::Closed),
            ],
        );
        assert!(app.floating.is_empty() && !app.workspace.is_visible(Panel::English));
        send(&mut app, [Message::Toggle(Panel::English)]);
        assert!(app.workspace.is_floating(Panel::English));
        assert_eq!(app.frames[0].0, Some(place));
        send(&mut app, [Message::Dock(Panel::English)]);
        assert!(app.floating.is_empty());
    }

    #[test]
    fn escape_closes_the_help_message_before_the_dialog() {
        let mut app = app();
        let help = Popup::Help(Topic::InfoDelay, Rectangle::default());
        send(&mut app, [Message::More(true), Message::Popup(help)]);
        let none = keyboard::Modifiers::empty();
        press(&mut app, Key::Named(Named::Escape), none);
        assert!(app.popup.is_none() && app.more_open);
        press(&mut app, Key::Named(Named::Escape), none);
        assert!(!app.more_open);
    }

    #[test]
    fn scrolling_up_stops_following_until_the_end() {
        let mut app = app();
        send(&mut app, [Message::Scrolled(Panel::English, 300.0, 0.0)]);
        // A new caption grows the list without moving the viewer.
        send(&mut app, [Message::Scrolled(Panel::English, 300.0, 40.0)]);
        assert!(app.reading[0].following);
        send(&mut app, [Message::Scrolled(Panel::English, 200.0, 140.0)]);
        assert!(!app.reading[0].following);
        send(&mut app, [Message::Scrolled(Panel::English, 340.0, 0.0)]);
        assert!(app.reading[0].following);
    }

    #[test]
    fn opening_problems_clears_the_new_count() {
        let mut app = app();
        let gap = Problem::AudioGap(Duration::from_secs(1));
        app.status.problems.record(Duration::ZERO, 0, gap);
        send(&mut app, [Message::Show(Screen::Status)]);
        assert_eq!(app.status.problems.new, 1);
        send(&mut app, [Message::ShowStatus(StatusPage::Problems)]);
        assert_eq!(app.status.problems.new, 0);
    }

    #[test]
    fn the_service_is_asked_once_at_a_time() {
        let mut app = app();
        send(&mut app, [Message::Show(Screen::Settings)]);
        assert!(!app.checking_service);
        send(&mut app, [Message::Show(Screen::Status)]);
        assert!(app.checking_service);
        let gone = Err(Failure::ServiceUnreachable);
        send(&mut app, [Message::Service(gone.clone())]);
        assert!(!app.checking_service && app.service == Some(gone));
    }

    #[test]
    fn command_numbers_open_screens_and_option_command_numbers_toggle_panels() {
        let mut app = app();
        let number = |n: &str| Key::Character(n.into());
        let both = keyboard::Modifiers::COMMAND | keyboard::Modifiers::ALT;
        for (n, screen) in [
            ("2", Screen::Status),
            ("3", Screen::Status), // ⌘3 does nothing
            (",", Screen::Settings),
            ("1", Screen::Transcribe),
        ] {
            press(&mut app, number(n), keyboard::Modifiers::COMMAND);
            assert_eq!(app.screen, screen);
        }
        assert!(!app.workspace.is_visible(Panel::Corrected));
        press(&mut app, number("2"), both);
        assert!(app.workspace.is_visible(Panel::Corrected));
        assert_eq!(app.screen, Screen::Transcribe);
    }

    #[test]
    fn caption_size_shortcuts_stay_in_range() {
        let mut app = app();
        for _ in 0..20 {
            press(
                &mut app,
                Key::Character("=".into()),
                keyboard::Modifiers::COMMAND,
            );
        }
        assert_eq!(app.caption_size, 36);
        for _ in 0..20 {
            press(
                &mut app,
                Key::Character("-".into()),
                keyboard::Modifiers::COMMAND,
            );
        }
        assert_eq!(app.caption_size, 14);
    }

    #[test]
    fn times_are_short_until_an_hour() {
        assert_eq!(elapsed(62), "1:02");
        assert_eq!(elapsed(3723), "1:02:03");
    }
}
