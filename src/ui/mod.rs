//! The main window, its panels and the floating panels.

mod app_keys;
mod corrections;
mod displays;
mod glide;
mod info;
mod measure;
mod motion;
mod panels;
mod quick_edit;
mod quit;
mod recordings;
mod set_aside;
mod settings;
mod setup;
mod shell;
mod shortcuts;
mod status;
mod style;
mod symbols;
mod workspace;

use std::cell::Cell;
use std::collections::HashMap;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use iced::advanced::input_method;
use iced::advanced::widget::{operate, operation::focusable::find_focused};
use iced::futures::stream;
use iced::keyboard::{self, Key};
use iced::theme::Mode;
use iced::widget::Id;
use iced::widget::operation::{focus, scroll_to, snap_to_end};
use iced::widget::scrollable::AbsoluteOffset;
use iced::{
    Element, Point, Rectangle, Size, Subscription, Task, Vector, event, mouse, time, window,
};
use jiff::Timestamp;
use jiff::tz::TimeZone;

use tokio::sync::{mpsc, oneshot, watch};

use crate::app::connection::{Connection, Key as ServiceKeyText, ServiceKey};
use crate::app::corrections::{CorrectionStore, Corrections};
use crate::app::links::Links;
use crate::app::live_text::{self, LiveSource, LiveText};
use crate::app::match_info::{InfoSource, MatchInfo, Received};
use crate::app::match_list::{Choice, Loaded, MatchList, MatchSource};
use crate::app::name_checking::NameChecking;
use crate::app::recordings::{self as recorded, About, Library, Player, Recorder, Recording};
use crate::app::rosters::{self, RosterSource, RosterStore, Rosters, Sheet, SheetProblem, Sheets};
use crate::app::session::{Pending, Sessions};
use crate::app::settings::{
    Appearance, CAPTION_SIZES, CaptionStyle, Frame, Host, InfoItem, InfoTab, KoreanMode,
    NameColors, Saver, Settings, TRANSLATION_MODEL, Translation, Windows,
};
use crate::app::status::{ServiceStatus, Status};
use crate::app::storage::SetAside;
use crate::app::translation::{Game, Translating};
use crate::domain::clubs::{Club, Side};
use crate::domain::corrections::{List, text_of};
use crate::domain::marks::{Finder, Mark};
use crate::domain::matches::Competition;
use crate::domain::pages::Pages;
use crate::domain::roster::{ClubRoster, MatchRoster};
use crate::domain::session::{
    AudioSource, Check, Failure, Outcome, Snapshot, State, Translation as Translated,
};
use crate::domain::status::{Feature, RequestFailure};
use corrections::Editing;
use glide::Glide;
use motion::{Motion, Shown};
use quick_edit::Quick;
use settings::{Draft, Notice, Typed};
use shortcuts::Action;
use style::Display;
use symbols::Symbols;
use workspace::{Layout, Panel, Workspace};

const MAIN_SIZE: Size = Size::new(1500.0, 900.0);
/// Fits the toolbar in one row during a session.
const MAIN_MIN_SIZE: Size = Size::new(1200.0, 700.0);
/// Of Settings and Match setup.
const DIALOG_SIZE: Size = Size::new(1200.0, 700.0);
const DIALOG_MIN_SIZE: Size = Size::new(800.0, 500.0);
/// Around a dialog, at least.
const DIALOG_MARGIN: f32 = 24.0;
const FLOATING_SIZE: Size = Size::new(640.0, 420.0);
const FLOATING_MIN_SIZE: Size = Size::new(320.0, 200.0);
const CHECK_SERVICE_EVERY: Duration = Duration::from_secs(5);
/// How often the position of a recording that plays is shown.
const PLAYER_MOVES: Duration = Duration::from_millis(200);
const DRAG_THRESHOLD: f32 = 10.0;
/// Gathers the many changes of moving or resizing a window into one write.
const SAVE_AFTER: Duration = Duration::from_millis(500);
const SUCCESS_SHOWN: Duration = Duration::from_secs(3);
const FAILURE_SHOWN: Duration = Duration::from_secs(6);

/// What the UI uses to do its work.
#[derive(Clone)]
pub struct Services {
    pub saver: Arc<Saver>,
    pub sessions: Arc<Sessions>,
    pub connection: Arc<Connection>,
    pub links: Arc<dyn Links>,
    pub match_source: Arc<dyn MatchSource>,
    pub info_source: Arc<dyn InfoSource>,
    pub live_source: Arc<dyn LiveSource>,
    pub roster_source: Arc<dyn RosterSource>,
    pub roster_store: Arc<dyn RosterStore>,
    pub sheets: Arc<dyn Sheets>,
    pub correction_store: Arc<dyn CorrectionStore>,
    pub highlightly_key: Arc<ServiceKey>,
    pub recorder: Arc<dyn Recorder>,
    pub library: Arc<dyn Library>,
    pub player: Rc<dyn Player>,
    /// Whether sessions get a file instead of live audio.
    pub is_replay: bool,
    /// Damaged files, to tell the viewer about.
    pub set_aside: Vec<SetAside>,
}

/// `before_quit` also runs when macOS ends the app without returning from here.
pub fn run(
    services: Services,
    settings: Settings,
    status: Status,
    before_quit: impl Fn() + Send + Sync + 'static,
) -> iced::Result {
    quit::set_before_quit(before_quit);
    // Iced could start an app more than once, but never does for a daemon.
    let status = Cell::new(Some(status));
    iced::daemon(
        move || {
            let status = status.take().expect("the app starts once");
            App::boot(services.clone(), settings.clone(), status)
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
    Recordings,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Dialog {
    /// What was lost to damaged files, at launch over Match setup.
    SetAside,
    More,
    Setup,
    Settings,
    /// Of the squads, over Match setup.
    Advanced,
    /// The editor of the auto-correction entries, over Advanced.
    Corrections,
    /// The names of a squad and the quick editor, over the editor.
    Quick,
    /// The question before it.
    DeleteRecording,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SettingsPage {
    General,
    Appearance,
    Transcribe,
    NameChecking,
    Translate,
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
    Match,
    Squads,
    AutoCorrection,
    AudioSource,
    Record,
    Highlightly,
    Requests,
    Sampling,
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
    /// The newest answer about oMLX, if the session ended because it was not reachable.
    checked: Option<Result<(), Failure>>,
    /// Gone once Stop was pressed.
    stop: Option<oneshot::Sender<()>>,
    listening_since: Option<Instant>,
    /// Seconds of listening.
    elapsed: u32,
    model: String,
    /// The clubs, if a match was chosen.
    match_name: Option<String>,
    /// Whether names were to be checked. Without squads, they still are not.
    name_checking: bool,
    /// Whether the names really are checked.
    checks_names: bool,
    /// Takes the match's players when they become known.
    rosters: mpsc::UnboundedSender<MatchRoster>,
    /// The switch of its recordings.
    record: watch::Sender<recorded::Switch>,
    /// What they say about it.
    about: Arc<About>,
    korean: KoreanMode,
    pages: Pages,
    /// The people whose names Vivid colors.
    players: Option<MatchRoster>,
    /// What Vivid colors in each text that was on screen.
    marks: HashMap<Arc<str>, Vec<Mark>>,
    /// The same for the confirmed words of the caption still being spoken.
    tail_marks: Vec<Mark>,
}

impl Session {
    fn use_players(&mut self, roster: MatchRoster) {
        self.players = Some(roster);
        self.marks.clear();
    }

    /// How many captions have their final text in a panel, counted from the first.
    fn finished(&self, panel: Panel) -> usize {
        let Snapshot {
            checks,
            translations,
            ..
        } = &self.snapshot;
        match (panel, checks, translations) {
            (Panel::Corrected, Some(checks), _) => {
                let waiting = checks.list.iter().position(|c| *c == Check::Waiting);
                waiting.unwrap_or(checks.list.len())
            }
            (Panel::Korean, _, Some(translations)) => {
                let list = &translations.list;
                let waiting = list.iter().position(|t| *t == Translated::Waiting);
                waiting.unwrap_or(list.len())
            }
            _ => usize::MAX,
        }
    }

    /// Begins new pages, and clears the panels that can move to one. Returns those.
    fn turn_pages(&mut self, settings: &Settings, reading: &[Reading; 3]) -> Vec<Panel> {
        let first = |pages: &Pages| Panel::CAPTIONS.map(|p| pages.visible(p as usize).start);
        let before = first(&self.pages);
        self.pages.set_every(settings.clear_every());
        // Simple shows nothing of a caption before its first confirmed word.
        let is_simple = settings.caption_style == CaptionStyle::Simple;
        let tail = self.snapshot.tail.as_ref();
        let tail = tail.filter(|tail| !is_simple || !tail.confirmed.is_empty());
        let starts = self.snapshot.captions.iter().map(|caption| caption.start);
        self.pages.note(starts.chain(tail.map(|tail| tail.start)));
        for panel in Panel::CAPTIONS {
            let following = reading[panel as usize].following;
            let finished = self.finished(panel);
            self.pages.turn(panel as usize, finished, following);
        }
        let after = first(&self.pages);
        let panels = Panel::CAPTIONS.into_iter();
        panels
            .filter(|panel| before[*panel as usize] != after[*panel as usize])
            .collect()
    }

    /// Searches the captions on screen, each only once.
    fn find_marks(&mut self) {
        let snapshot = &self.snapshot;
        let visible = |panel| self.pages.visible(panel as usize);
        let checks = snapshot.checks.iter().flat_map(|checks| &checks.list);
        let checks = snapshot.captions.iter().zip(checks).enumerate();
        let corrected = checks
            .filter(|(index, _)| visible(Panel::Corrected).contains(index))
            .map(|(index, (caption, _))| {
                let corrected = snapshot.checks.as_ref();
                text_of(&caption.text, corrected.and_then(|c| c.corrected(index)))
            });
        let captions = snapshot.captions.iter().enumerate();
        let english = captions
            .filter(|(index, _)| visible(Panel::English).contains(index))
            .map(|(_, caption)| &caption.text)
            .chain(corrected);
        let list = snapshot.translations.iter().flat_map(|list| &list.list);
        let korean = list
            .enumerate()
            .filter(|(index, _)| visible(Panel::Korean).contains(index))
            .filter_map(|(_, translated)| match translated {
                Translated::Korean(korean) => Some(&korean.text),
                _ => None,
            });
        let finder = Finder::new(self.players.as_ref());
        for text in english {
            if !self.marks.contains_key(text) {
                self.marks.insert(text.clone(), finder.english(text));
            }
        }
        for text in korean {
            if !self.marks.contains_key(text) {
                self.marks.insert(text.clone(), finder.korean(text));
            }
        }
        let tail = snapshot.tail.as_ref();
        self.tail_marks = tail.map_or(Vec::new(), |tail| finder.english(&tail.confirmed));
    }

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

/// The corner of a dialog held by the pointer.
#[derive(Debug, Clone, Copy)]
struct Resize {
    dialog: Dialog,
    from: Size,
    /// What was saved before, for Esc.
    saved: Option<(f32, f32)>,
    pressed_at: Option<Point>,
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
    /// During a scroll, where it goes.
    offset: f32,
    /// The largest offset.
    end: f32,
}

const AT_LATEST: Reading = Reading {
    following: true,
    offset: 0.0,
    end: 0.0,
};

/// Where the Problem list is scrolled to.
#[derive(Debug, Clone, Copy, Default)]
struct ProblemScroll {
    offset: f32,
    /// Unless the list is at its top, the number of a line near it, and how far down that line is.
    /// New lines and longer ones above it move it.
    anchor: Option<(u64, Option<f32>)>,
}

/// Where Info is scrolled to, and what it held then.
#[derive(Debug, Clone, Copy, Default)]
struct InfoScroll {
    offset: f32,
    height: f32,
    lines: usize,
}

struct App {
    main: window::Id,
    main_size: Size,
    /// What macOS uses now.
    system_mode: Mode,
    display: Display,
    screen: Screen,
    /// The open dialogs. Only the last one is shown.
    dialogs: Vec<Dialog>,
    motion: Motion,
    symbols: Symbols,
    matches: MatchList,
    /// The two lists of **Choose clubs…**, while they are open.
    by_hand: Option<setup::ByHand>,
    status_page: StatusPage,
    settings_page: SettingsPage,
    floating: HashMap<window::Id, Panel>,
    session: Option<Session>,
    info: MatchInfo,
    live: LiveText,
    rosters: Rosters,
    /// The match sheet that could not be read.
    sheet_problem: Option<(PathBuf, SheetProblem)>,
    /// Whether Advanced lists the Korean pages.
    korean_credits_open: bool,
    corrections: Corrections,
    editing: Editing,
    quick: Quick,
    stop_composing: fn(),
    info_scroll: InfoScroll,
    problem_scroll: ProblemScroll,
    status: Status,
    shelf: recordings::Shelf,
    recorder: Recording,
    /// The newest answer about the model service.
    service: Option<Result<ServiceStatus, Failure>>,
    checking_service: bool,
    /// Counts connection changes and tests, so late answers to older ones are ignored.
    attempt: u32,
    draft: Draft,
    /// Why the values were not saved, or why the last test failed.
    connection_problem: Option<String>,
    key_not_saved: bool,
    /// What the Highlightly key field holds until **Save key**.
    highlightly_draft: Typed,
    highlightly_key_unusable: bool,
    highlightly_key_not_saved: bool,
    notice: Option<Notice>,
    /// The transcription models oMLX has, once it answered.
    models: Option<Vec<String>>,
    /// The models for checking names, once oMLX answered.
    text_models: Option<Vec<String>>,
    highlighted: Option<usize>,
    reading: [Reading; 3],
    /// The scrolls in progress.
    glides: [Option<Glide>; 3],
    is_motion_reduced: fn() -> bool,
    /// Set while panels are being placed, when Iced reports offsets that are not the viewer's.
    settling: bool,
    drag: Option<Drag>,
    resize: Option<Resize>,
    popup: Option<Popup>,
    quit_asked: bool,
    /// The checkbox in the quit question.
    skip_next_time: bool,
    settings: Settings,
    /// The settings last passed on to be saved.
    saved: Settings,
    services: Services,
}

#[derive(Debug, Clone)]
enum Message {
    Show(Screen),
    ShowStatus(StatusPage),
    ShowSettings(SettingsPage),
    Open(Dialog),
    CloseDialog,
    PressCorner(Dialog),
    RefreshMatches,
    Matches(Loaded),
    ChooseMatch(String),
    ChooseClubs,
    ChooseClub(usize, &'static Club),
    NoMatch,
    UseLast,
    PickSheet,
    SheetPicked(Option<PathBuf>),
    /// Which choice was in use when the sheet was asked for.
    Sheet(
        Box<Option<Choice>>,
        PathBuf,
        Result<[ClubRoster; 2], SheetProblem>,
    ),
    Squads(rosters::Loaded),
    RefreshSquads,
    Opponent(usize, Option<usize>),
    KoreanCredits,
    /// Shows the entries of the home team or the away team.
    CorrectionTeam(usize),
    /// The left or the right side of a new entry.
    CorrectionTyped(List, usize, Typed),
    AddCorrection(List),
    DeleteCorrection(List, usize),
    FinishCorrections,
    /// The syllable an input method is building, or `None` when it closed.
    Composing(Option<Typed>),
    /// The field it is in.
    ComposingIn(Id),
    /// The left button went down, which ends a syllable.
    Pressed,
    /// The entries of a side, in the list shown or another one.
    QuickShow(usize, Option<List>),
    /// A row by its key, and a side of it.
    QuickTyped(u64, usize, Typed),
    QuickPaused(u64),
    QuickNext(u64, usize),
    QuickAdd,
    CopyName(Typed),
    CopyShown(u64),
    StartOrStop,
    Snapshot(u64, Snapshot),
    Record(bool),
    Recorder(Recording),
    Recordings(recordings::Event),
    AudioSource(AudioSource),
    Toggle(Panel),
    Hide(Panel),
    Float(Panel),
    Dock(Panel),
    MoveToNext(Panel),
    OpenLayouts,
    SetLayout(Layout),
    ResetLayout,
    NameChecking(bool),
    Korean(KoreanMode),
    MatchInfo(bool),
    Delay(Delay),
    CaptionSize(u32),
    ShowTimes(bool),
    CaptionStyle(CaptionStyle),
    NameColors(NameColors),
    ClearCaptions(bool),
    ClearSeconds(u32),
    Help(Topic),
    Popup(Popup),
    ClosePopup,
    ClearProblems,
    CheckService,
    ShowAudioSetting(AudioSource),
    /// Opens Settings → Transcribe.
    ChooseModel,
    Service(u32, Result<ServiceStatus, Failure>),
    Models(u32, Result<Vec<String>, RequestFailure>),
    TextModels(u32, Result<Vec<String>, RequestFailure>),
    Appearance(Appearance),
    Host(Host),
    Port(String),
    Key(Typed),
    SaveAndTest,
    Tested(u32, Result<Vec<String>, RequestFailure>),
    KeySaved(bool),
    RemoveKey,
    HighlightlyKey(Typed),
    SaveHighlightlyKey,
    RemoveHighlightlyKey,
    HighlightlyKeySaved(bool),
    HideNotice(u32),
    Model(String),
    NameModel(String),
    WindowSeconds(u32),
    IntervalSeconds(u32),
    Translation(Translation),
    Restore(SettingsPage),
    ShowLogs,
    ShowSaved,
    PressHeader(Panel),
    GridMeasured(Rectangle),
    PointerMoved(window::Id, Point),
    PointerReleased,
    Scrolled(Panel, f32, f32),
    Frame(Instant),
    Settled,
    Latest(Panel),
    Highlight(Panel, usize),
    Centered(Panel, f32, f32),
    Info(Received),
    TryInfoAgain,
    ShowResult,
    LiveText(live_text::Received),
    TryLiveTextAgain,
    OpenLink(String),
    /// The offset and the height of the content.
    InfoScrolled(f32, f32),
    ProblemsScrolled(f32),
    /// How far down the line with this number is.
    ProblemPlaced(u64, f32),
    InfoTab(InfoTab),
    InfoItem(InfoItem),
    Tick,
    Window(window::Id, window::Event),
    Shortcut(window::Id, Action),
    Mode(Mode),
    Scale(f32),
    AskToQuit,
    SkipNextTime(bool),
    CancelQuit,
    Quit,
    AskBeforeQuitting(bool),
}

fn squads_task(request: Option<Pending<rosters::Loaded>>) -> Task<Message> {
    request.map_or_else(Task::none, |request| {
        Task::perform(request, Message::Squads)
    })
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
const INFO_ID: Id = Id::new("info");

impl App {
    fn new(main: window::Id, services: Services, settings: Settings, status: Status) -> Self {
        let display = Display {
            mode: Mode::Light,
            scale: 2.0,
        };
        let mut dialogs = vec![Dialog::Setup];
        if !services.set_aside.is_empty() {
            dialogs.push(Dialog::SetAside);
        }
        let shown = Shown {
            dialog: dialogs.last().copied(),
            popup: None,
            screen: Screen::Transcribe,
            status_page: StatusPage::Overall,
            settings_page: SettingsPage::General,
        };
        let mut app = Self {
            main,
            main_size: size_of(settings.windows.main, MAIN_SIZE, MAIN_MIN_SIZE),
            system_mode: Mode::Light,
            display,
            screen: shown.screen,
            dialogs,
            motion: Motion::new(shown),
            symbols: Symbols::new(display),
            matches: MatchList::new(services.match_source.clone(), settings.last_clubs()),
            by_hand: None,
            status_page: shown.status_page,
            settings_page: shown.settings_page,
            floating: HashMap::new(),
            session: None,
            info: MatchInfo::new(services.info_source.clone()),
            live: LiveText::new(services.live_source.clone()),
            rosters: Rosters::new(
                services.roster_source.clone(),
                services.roster_store.clone(),
            ),
            sheet_problem: None,
            korean_credits_open: false,
            corrections: Corrections::load(services.correction_store.clone()),
            editing: Editing::default(),
            quick: Quick::default(),
            stop_composing: quick_edit::stop_composing,
            info_scroll: InfoScroll::default(),
            problem_scroll: ProblemScroll::default(),
            status,
            shelf: recordings::Shelf::default(),
            recorder: Recording::default(),
            service: None,
            checking_service: false,
            attempt: 0,
            draft: Draft::new(settings.omlx),
            connection_problem: None,
            key_not_saved: false,
            highlightly_draft: Typed::default(),
            highlightly_key_unusable: false,
            highlightly_key_not_saved: false,
            notice: None,
            models: None,
            text_models: None,
            highlighted: None,
            reading: [AT_LATEST; 3],
            glides: [const { None }; 3],
            is_motion_reduced: motion::is_reduced,
            settling: false,
            drag: None,
            resize: None,
            popup: None,
            quit_asked: false,
            skip_next_time: false,
            saved: settings.clone(),
            settings,
            services,
        };
        app.matches.last_sheet = app.settings.last_sheet.clone();
        app.use_appearance();
        app
    }

    fn boot(services: Services, settings: Settings, status: Status) -> (Self, Task<Message>) {
        let (main, open) = window::open(window::Settings {
            size: size_of(settings.windows.main, MAIN_SIZE, MAIN_MIN_SIZE),
            min_size: Some(MAIN_MIN_SIZE),
            position: settings.windows.main.position.map_or(
                window::Position::Centered,
                |(x, y)| {
                    let size = size_of(settings.windows.main, MAIN_SIZE, MAIN_MIN_SIZE);
                    window::Position::Specific(displays::reachable(
                        Point::new(x, y),
                        size,
                        &displays::all(),
                    ))
                },
            ),
            exit_on_close_request: false,
            ..window::Settings::default()
        });
        let mut app = Self::new(main, services, settings, status);
        tracing::info!(
            ask_before_quitting = app.settings.ask_before_quitting,
            appearance = ?app.settings.appearance,
            audio_source = ?app.settings.audio_source,
            model = app.settings.transcription.model,
            window_seconds = app.settings.transcription.window_seconds,
            interval_seconds = app.settings.transcription.interval_seconds,
            name_checking = app.settings.name_checking.is_on,
            name_model = app.settings.name_checking.model,
            korean_translation = ?app.settings.korean_translation,
            "settings in effect"
        );
        let ready = open.then(move |id| window::scale_factor(id).map(Message::Scale));
        let panels = app.placed();
        let matches = app.open_matches();
        let recorder = stream::unfold(app.services.recorder.state(), |mut state| async move {
            state.changed().await.ok()?;
            let newest = state.borrow_and_update().clone();
            Some((newest, state))
        });
        let tasks = [
            ready,
            iced::system::theme().map(Message::Mode),
            panels,
            matches,
            Task::run(recorder, Message::Recorder),
        ];
        (app, Task::batch(tasks))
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
            None => app_keys::app_keys(shell::view(self), self.dialog() == Some(Dialog::Quick)),
        }
    }

    fn subscription(&self) -> Subscription<Message> {
        let mut all = vec![
            window::events().map(|(id, event)| Message::Window(id, event)),
            event::listen_with(pressed),
            iced::system::theme_changes().map(Message::Mode),
            event::listen_with(held_pointer),
            event::listen_with(composed),
            Subscription::run(quit::requests).map(|()| Message::AskToQuit),
        ];
        let status_open = self.screen == Screen::Status;
        if self.is_running() || status_open || self.info.choice().is_some() {
            all.push(time::every(Duration::from_secs(1)).map(|_| Message::Tick));
        } else if self.shows_setup() {
            // Keeps the clock and the time left to each kickoff right.
            all.push(time::every(Duration::from_secs(10)).map(|_| Message::Tick));
        }
        if self.shelf.is_playing {
            let moved = |_| Message::Recordings(recordings::Event::Moved);
            all.push(time::every(PLAYER_MOVES).map(moved));
        }
        if self.shows_service() {
            all.push(time::every(CHECK_SERVICE_EVERY).map(|_| Message::CheckService));
        }
        if self.motion.is_moving() || self.glides.iter().any(Option::is_some) {
            all.push(window::frames().map(Message::Frame));
        }
        Subscription::batch(all)
    }

    fn is_running(&self) -> bool {
        self.session.as_ref().is_some_and(Session::is_running)
    }

    /// Whether the next session is to check names.
    fn checks_names(&self) -> bool {
        self.settings.name_checking.is_on && self.matches.choice.is_some()
    }

    fn set_korean(&mut self, mode: KoreanMode) {
        let was_on = self.settings.korean_translation != KoreanMode::Off;
        self.settings.korean_translation = mode;
        let on = mode != KoreanMode::Off;
        if on != was_on {
            self.show_or_hide(Panel::Korean, on);
        }
    }

    /// Call it when names can no longer be checked.
    fn leave_after_correction(&mut self) {
        if self.settings.korean_translation == KoreanMode::AfterCorrection {
            self.set_korean(KoreanMode::Off);
        }
    }

    fn read_sheet(&mut self, path: PathBuf) -> Task<Message> {
        let (sheets, choice) = (self.services.sheets.clone(), self.matches.choice.clone());
        Task::perform(
            async move {
                let file = path.clone();
                let read = tokio::task::spawn_blocking(move || sheets.read(&file)).await;
                (path, read.unwrap_or(Err(SheetProblem::Unreadable)))
            },
            move |(path, result)| Message::Sheet(Box::new(choice.clone()), path, result),
        )
    }

    fn shows_setup(&self) -> bool {
        self.dialog() == Some(Dialog::Setup)
    }

    /// The dialog in front.
    fn dialog(&self) -> Option<Dialog> {
        self.dialogs.last().copied()
    }

    /// As last chosen, as far as the window has room.
    fn dialog_size(&self, dialog: Dialog) -> Size {
        let windows = &self.settings.windows;
        let size = match dialog {
            Dialog::Setup => windows.match_setup,
            _ => windows.settings,
        };
        let (width, height) = size.unwrap_or((DIALOG_SIZE.width, DIALOG_SIZE.height));
        let room = |side: f32| side - 2.0 * DIALOG_MARGIN;
        Size::new(
            width
                .max(DIALOG_MIN_SIZE.width)
                .min(room(self.main_size.width)),
            height
                .max(DIALOG_MIN_SIZE.height)
                .min(room(self.main_size.height)),
        )
    }

    fn update(&mut self, message: Message) -> Task<Message> {
        let mut has_news = matches!(message, Message::Snapshot(..));
        let has_squads = matches!(message, Message::Squads(_));
        let task = self.handle(message);
        let shown = Shown {
            dialog: self.dialog(),
            popup: self.popup,
            screen: self.screen,
            status_page: self.status_page,
            settings_page: self.settings_page,
        };
        self.motion
            .follow(shown, self.is_motion_reduced, Instant::now());
        let choice = self.matches.choice.as_ref();
        let squads = self.rosters.follow(choice, Timestamp::now());
        let task = Task::batch([task, squads_task(squads)]);
        let name = |side: &Side| side.name().to_owned();
        let last = self.matches.last.as_ref();
        self.settings.last_match = last.map(|(home, away)| [name(home), name(away)]);
        self.settings.last_sheet = self.matches.last_sheet.clone();
        let followed = self.matches.choice.as_ref();
        let followed = followed.filter(|_| self.settings.match_info);
        self.info.follow(followed);
        self.live.follow(followed);
        let has_lineups = match (self.info.game(), self.info.lineups()) {
            (Some(game), Some(lineups)) => self.rosters.use_lineups(game, lineups),
            _ => false,
        };
        // Both can arrive after Start, in either order.
        if (has_squads || has_lineups)
            && let Some(session) = self.session.as_mut().filter(|session| session.is_running())
            && let Some(roster) = self.rosters.roster()
        {
            let rules = self.corrections.rules(self.matches.choice.as_ref());
            session.use_players(rules.respell(roster.clone()));
            has_news = true;
            if has_lineups {
                let _ = session.rosters.send(roster);
            }
            let squads = self.rosters.full().map(|full| full.clubs);
            if session.about.squads != squads {
                let about = Arc::make_mut(&mut session.about);
                about.squads = squads;
                if self.settings.record {
                    session.record.send_replace(Some(session.about.clone()));
                }
            }
        }
        let task = Task::batch([task, self.refresh_captions(has_news)]);
        if self.settings == self.saved {
            return task;
        }
        if self.settings.transcription.model != self.saved.transcription.model {
            self.status.model_changed(Feature::Transcription);
        }
        if self.settings.name_checking.model != self.saved.name_checking.model {
            self.status.model_changed(Feature::NameChecking);
        }
        self.saved = self.settings.clone();
        let saver = self.services.saver.clone();
        if !saver.set(self.saved.clone()) {
            return task;
        }
        let save = Task::future(async move {
            tokio::time::sleep(SAVE_AFTER).await;
            saver.flush();
        });
        Task::batch([task, save.discard()])
    }

    /// Clears the caption panels when it is time, and finds what Vivid colors. `has_news` is
    /// whether the captions or the players changed.
    fn refresh_captions(&mut self, has_news: bool) -> Task<Message> {
        let Some(session) = &mut self.session else {
            return Task::none();
        };
        let cleared = session.turn_pages(&self.settings, &self.reading);
        let is_new_style = self.settings.caption_style != self.saved.caption_style;
        if self.settings.caption_style == CaptionStyle::Vivid
            && (has_news || is_new_style || !cleared.is_empty())
        {
            session.find_marks();
        }
        if cleared.is_empty() {
            return Task::none();
        }
        // Otherwise the shorter list looks as if the viewer had scrolled up.
        for panel in cleared {
            self.reading[panel as usize] = AT_LATEST;
        }
        self.restore_scroll()
    }

    fn handle(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Show(screen) => {
                let entered = self.screen != screen;
                self.screen = screen;
                if entered {
                    self.problem_scroll = ProblemScroll::default();
                }
                self.save_quick();
                self.dialogs.clear();
                self.popup = None;
                self.note_problems_seen();
                let recordings = if self.shows_recordings() {
                    self.list_recordings()
                } else {
                    self.pause_recording();
                    Task::none()
                };
                return Task::batch([self.restore_scroll(), self.opened(entered), recordings]);
            }
            Message::Open(
                Dialog::Setup | Dialog::Advanced | Dialog::Corrections | Dialog::Quick,
            ) if self.is_running() => {}
            Message::Open(Dialog::Quick) => return self.open_quick(),
            Message::Open(Dialog::Advanced) if self.matches.choice.is_none() => {}
            Message::Open(dialog) => {
                let entered = !self.dialogs.contains(&dialog);
                self.dialogs.retain(|open| *open != dialog);
                self.dialogs.push(dialog);
                self.popup = None;
                return match dialog {
                    Dialog::SetAside
                    | Dialog::More
                    | Dialog::Advanced
                    | Dialog::Quick
                    | Dialog::DeleteRecording => Task::none(),
                    Dialog::Corrections => {
                        let choice = self.matches.choice.as_ref();
                        let teams = choice.map(|choice| {
                            [&choice.home, &choice.away].map(|side| side.name().to_owned())
                        });
                        self.editing = Editing {
                            teams: teams.unwrap_or_default(),
                            ..Editing::default()
                        };
                        focus(corrections::field_id(List::English, 0))
                    }
                    Dialog::Setup => self.open_matches(),
                    Dialog::Settings => self.opened(entered),
                };
            }
            Message::CloseDialog => {
                if !self.close_quick() {
                    return Task::none();
                }
                self.dialogs.pop();
                self.popup = None;
                // Settings can have been over Match setup, with a new key.
                return self.open_matches();
            }
            Message::PressCorner(dialog) => {
                self.resize = Some(Resize {
                    dialog,
                    from: self.dialog_size(dialog),
                    saved: *saved_size(&mut self.settings.windows, dialog),
                    pressed_at: None,
                });
            }
            Message::RefreshMatches => {
                return Task::perform(self.matches.refresh(Timestamp::now()), Message::Matches);
            }
            Message::Matches(loaded) => {
                let is_running = self.is_running();
                self.matches.loaded(loaded, Timestamp::now(), is_running);
                if let Some(path) = self.matches.sheet_to_restore() {
                    return self.read_sheet(path);
                }
            }
            Message::PickSheet if !self.is_running() => {
                return Task::perform(self.services.sheets.pick(), Message::SheetPicked);
            }
            Message::SheetPicked(Some(path)) => return self.read_sheet(path),
            // A newer choice wins, and a session keeps its clubs.
            Message::Sheet(choice, path, result)
                if *choice == self.matches.choice && !self.is_running() =>
            {
                match result {
                    Ok(clubs) => {
                        self.by_hand = None;
                        self.sheet_problem = None;
                        self.matches.choose_sheet(Sheet { path, clubs });
                    }
                    Err(problem) => self.sheet_problem = Some((path, problem)),
                }
            }
            Message::SheetPicked(None) | Message::Sheet(..) => {}
            Message::Squads(loaded) => {
                // The rows are built again, and an entry can move to the row of its name.
                self.pause_quick(self.quick.pauses());
                self.rosters.loaded(loaded);
                self.refresh_quick();
            }
            Message::RefreshSquads => return squads_task(self.rosters.refresh(Timestamp::now())),
            Message::Opponent(side, index) if !self.is_running() => {
                return squads_task(self.rosters.select(side, index));
            }
            Message::KoreanCredits => self.korean_credits_open = !self.korean_credits_open,
            Message::CorrectionTeam(side) => {
                if self.add_typed_corrections() {
                    self.editing = Editing {
                        teams: std::mem::take(&mut self.editing.teams),
                        side,
                        ..Editing::default()
                    };
                }
            }
            Message::CorrectionTyped(list, side, typed) => {
                self.editing.drafts[list as usize][side] = typed;
                self.editing.refusal = None;
            }
            Message::AddCorrection(list) => {
                if self.add_correction(list) {
                    return focus(corrections::field_id(list, 0));
                }
            }
            Message::DeleteCorrection(list, index) => {
                let team = self.editing.team().to_owned();
                self.corrections.delete(&team, list, index);
                self.editing.refusal = None;
            }
            Message::Composing(Some(syllable)) => {
                let begins = self.editing.composing.0.is_empty() && !syllable.0.is_empty();
                self.editing.composing = syllable;
                if begins {
                    self.editing.composing_in = None;
                    return operate(find_focused()).map(Message::ComposingIn);
                }
                return self.compose_quick();
            }
            Message::ComposingIn(field) => {
                self.editing.composing_in = Some(field);
                return self.compose_quick();
            }
            Message::Composing(None) => return self.keep_composed(),
            Message::Pressed => {
                if !self.editing.composing.0.is_empty() {
                    (self.stop_composing)();
                    return self.keep_composed();
                }
            }
            Message::QuickShow(side, list) => self.show_quick(side, list),
            Message::QuickTyped(key, side, typed) => return self.type_quick(key, side, typed),
            Message::QuickPaused(typed) => self.pause_quick(typed),
            Message::QuickNext(key, side) => return self.next_quick(key, side),
            Message::QuickAdd => return self.add_quick_row(),
            Message::CopyName(name) => return self.copy_name(name),
            Message::CopyShown(count) => self.end_copy(count),
            Message::FinishCorrections => {
                if self.add_typed_corrections() {
                    return self.update(Message::CloseDialog);
                }
            }
            Message::ChooseMatch(id) if !self.is_running() => {
                self.sheet_problem = None;
                self.by_hand = None;
                let day = self.matches.day.as_ref();
                let game = day.and_then(|day| day.matches.iter().find(|game| game.id == id));
                if let Some(choice) = game.map(Choice::from_game) {
                    self.matches.choose(Some(choice));
                }
            }
            Message::ChooseClubs => {
                self.by_hand = match self.by_hand {
                    Some(_) => None,
                    None => Some([None, None]),
                }
            }
            Message::ChooseClub(side, club) if !self.is_running() => {
                let picked = self.by_hand.get_or_insert_default();
                picked[side] = Some(club);
                if let [Some(home), Some(away)] = *picked
                    && home != away
                {
                    self.matches.choose(Some(Choice {
                        home: Side::Club(home),
                        away: Side::Club(away),
                        game: None,
                        sheet: None,
                    }));
                }
            }
            Message::NoMatch if !self.is_running() => {
                self.sheet_problem = None;
                self.by_hand = None;
                // **After correction** stays, as at launch. The arrow keys pass over this row, and
                // Start leaves it out without a match.
                self.matches.choose(None);
            }
            Message::UseLast if !self.is_running() => {
                self.sheet_problem = None;
                self.by_hand = None;
                if let Some(path) = self.matches.last_sheet.clone() {
                    return self.read_sheet(path);
                }
                if let Some((home, away)) = self.matches.last.clone() {
                    self.matches.choose(Some(Choice {
                        home,
                        away,
                        game: None,
                        sheet: None,
                    }));
                }
            }
            Message::ShowSettings(page) => {
                let entered = self.settings_page != page;
                self.settings_page = page;
                return self.opened(entered);
            }
            Message::ShowStatus(page) => {
                if self.status_page != page {
                    self.problem_scroll = ProblemScroll::default();
                }
                self.status_page = page;
                self.note_problems_seen();
            }
            Message::StartOrStop => return self.start_or_stop(),
            Message::Snapshot(id, snapshot) => return self.show_snapshot(id, snapshot),
            Message::Record(on) => {
                self.settings.record = on;
                if let Some(session) = &self.session {
                    session
                        .record
                        .send_replace(on.then(|| session.about.clone()));
                }
            }
            Message::Recorder(state) => {
                self.recorder = state;
                if self.shows_recordings() {
                    return self.list_recordings();
                }
            }
            Message::Recordings(event) => return self.recordings(event),
            Message::AudioSource(source) if !self.is_running() => {
                self.settings.audio_source = source
            }
            Message::Toggle(panel) => {
                if self.settings.workspace.is_visible(panel) {
                    self.settings.workspace.hide(panel);
                } else {
                    self.settings.workspace.show(panel);
                }
                return self.placed();
            }
            Message::Hide(panel) => {
                self.settings.workspace.hide(panel);
                return self.placed();
            }
            Message::Float(panel) => {
                self.settings.workspace.float(panel);
                return self.placed();
            }
            Message::Dock(panel) => {
                self.settings.workspace.dock(panel);
                return self.placed();
            }
            Message::MoveToNext(panel) => {
                self.settings.workspace.move_to_next(panel);
                return self.placed();
            }
            Message::OpenLayouts => {
                return measure::bounds(LAYOUT_ID)
                    .map(|bounds| Message::Popup(Popup::Layouts(bounds)));
            }
            Message::SetLayout(layout) => {
                self.popup = None;
                self.settings.workspace.set_layout(layout);
                return self.placed();
            }
            Message::ResetLayout => {
                self.settings.workspace = Workspace::default();
                return self.placed();
            }
            Message::NameChecking(on) if !self.is_running() => {
                self.settings.name_checking.is_on = on;
                self.show_or_hide(Panel::Corrected, on);
                if !on {
                    self.leave_after_correction();
                }
                return self.placed();
            }
            Message::Korean(mode) if !self.is_running() => {
                self.set_korean(mode);
                return self.placed();
            }
            // Fixed during a session.
            Message::AudioSource(_)
            | Message::NameChecking(_)
            | Message::Korean(_)
            | Message::ChooseMatch(_)
            | Message::ChooseClub(..)
            | Message::NoMatch
            | Message::PickSheet
            | Message::Opponent(..)
            | Message::UseLast => {}
            Message::MatchInfo(on) => {
                self.settings.match_info = on;
                self.show_or_hide(Panel::Info, on);
                return self.placed();
            }
            Message::Delay(Delay(seconds)) => self.settings.info_delay = seconds,
            Message::Info(received) => {
                let clock = self.status.now();
                self.info.received(received, clock, Timestamp::now());
            }
            Message::TryInfoAgain => self.info.try_again(),
            Message::ShowResult => self.info.reveal(),
            Message::LiveText(received) => {
                let clock = self.status.now();
                self.live.received(received, clock, Timestamp::now());
            }
            Message::TryLiveTextAgain => self.live.try_again(),
            Message::OpenLink(address) => {
                let links = self.services.links.clone();
                return Task::future(async move { links.open(&address) }).discard();
            }
            Message::InfoScrolled(offset, height) => return self.info_scrolled(offset, height),
            Message::CaptionSize(size) => {
                self.settings.caption_size =
                    size.clamp(*CAPTION_SIZES.start(), *CAPTION_SIZES.end());
            }
            Message::ShowTimes(show) => self.settings.show_times = show,
            Message::CaptionStyle(style) => self.settings.caption_style = style,
            Message::NameColors(colors) => self.settings.name_colors = colors,
            Message::ClearCaptions(clear) => self.settings.clear_captions = clear,
            Message::ClearSeconds(seconds) => self.settings.clear_seconds = seconds,
            Message::Help(topic) => {
                return measure::bounds(help_id(topic))
                    .map(move |bounds| Message::Popup(Popup::Help(topic, bounds)));
            }
            Message::Popup(popup) => self.popup = Some(popup),
            Message::ClosePopup => self.popup = None,
            Message::ClearProblems => {
                self.status.problems.clear();
                self.problem_scroll = ProblemScroll::default();
            }
            Message::ProblemsScrolled(offset) => return self.problems_scrolled(offset),
            Message::ProblemPlaced(number, y) => return self.problem_placed(number, y),
            Message::ShowAudioSetting(source) => {
                let links = self.services.links.clone();
                return Task::future(async move { links.show_audio_setting(source) }).discard();
            }
            Message::ChooseModel => {
                self.settings_page = SettingsPage::Transcribe;
                return self.update(Message::Open(Dialog::Settings));
            }
            Message::CheckService => return self.check_service(),
            Message::Service(attempt, service) if attempt == self.attempt => {
                if let Some(session) = &mut self.session
                    && session.snapshot.state
                        == State::Ended(Outcome::Interrupted(Failure::ServiceUnreachable))
                {
                    session.checked = Some(service.as_ref().map(|_| ()).map_err(|why| *why));
                }
                self.service = Some(service);
                self.checking_service = false;
            }
            Message::Models(attempt, Ok(models)) if attempt == self.attempt => {
                self.models = Some(models);
            }
            Message::TextModels(attempt, Ok(models)) if attempt == self.attempt => {
                self.text_models = Some(models);
            }
            Message::Models(..) | Message::TextModels(..) | Message::Service(..) => {}
            Message::Appearance(appearance) => {
                self.settings.appearance = appearance;
                self.use_appearance();
            }
            Message::ShowLogs => {
                let links = self.services.links.clone();
                return Task::future(async move { links.show_logs() }).discard();
            }
            Message::ShowSaved => {
                let links = self.services.links.clone();
                return Task::future(async move { links.show_saved() }).discard();
            }
            Message::KeySaved(saved) => self.key_not_saved = !saved,
            Message::HighlightlyKey(key) => {
                self.highlightly_draft = key;
                self.highlightly_key_unusable = false;
            }
            Message::SaveHighlightlyKey => {
                let key = ServiceKeyText::new(&self.highlightly_draft.0);
                self.highlightly_key_unusable = key.is_none();
                if key.is_some() {
                    return self.use_highlightly_key(key);
                }
            }
            Message::RemoveHighlightlyKey => return self.use_highlightly_key(None),
            Message::HighlightlyKeySaved(saved) => self.highlightly_key_not_saved = !saved,
            Message::Tested(attempt, result) if attempt == self.attempt => {
                return self.tested(result);
            }
            Message::HideNotice(attempt) if attempt == self.attempt => self.notice = None,
            Message::Tested(..) | Message::HideNotice(_) => {}
            Message::Restore(SettingsPage::Appearance) => {
                settings::restored(SettingsPage::Appearance, &mut self.settings);
                self.use_appearance();
            }
            // Fixed during a session.
            Message::Host(_)
            | Message::Port(_)
            | Message::Key(_)
            | Message::SaveAndTest
            | Message::RemoveKey
            | Message::Model(_)
            | Message::NameModel(_)
            | Message::WindowSeconds(_)
            | Message::IntervalSeconds(_)
            | Message::Translation(_)
            | Message::Restore(_)
                if self.is_running() => {}
            Message::Host(host) => self.draft.host = host,
            Message::Port(port) => self.draft.port = port,
            Message::Key(key) => self.draft.key = key,
            Message::SaveAndTest => return self.save_and_test(),
            Message::RemoveKey => {
                self.services.connection.key.set(None);
                return Task::batch([self.save_key(), self.connect()]);
            }
            Message::Model(model) => self.settings.transcription.model = model,
            Message::NameModel(model) => self.settings.name_checking.model = model,
            Message::WindowSeconds(seconds) => {
                self.settings.transcription.window_seconds = seconds;
            }
            Message::IntervalSeconds(seconds) => {
                self.settings.transcription.interval_seconds = seconds;
            }
            Message::Translation(translation) => self.settings.translation = translation,
            Message::Restore(page) => {
                settings::restored(page, &mut self.settings);
                self.update_quit_question();
                if page == SettingsPage::General {
                    return self.connect();
                }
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
                if window == self.main {
                    self.resize_to(pointer);
                }
                if let Some(drag) = self.drag.as_mut().filter(|_| window == self.main) {
                    drag.pressed_at.get_or_insert(pointer);
                    drag.pointer = pointer;
                }
            }
            Message::PointerReleased => {
                self.resize = None;
                if let Some(drag) = &mut self.drag {
                    drag.released = true;
                }
                return self.finish_drag();
            }
            Message::Scrolled(panel, offset, below) => {
                return self.scrolled(panel, offset, below);
            }
            Message::Frame(now) => {
                self.motion.advance(now);
                return self.glide(now);
            }
            Message::Settled => self.settling = false,
            Message::Latest(panel) => {
                self.reading[panel as usize].following = true;
                return self.glide_to(panel, self.reading[panel as usize].end);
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
                self.reading[panel as usize].following = largest - offset <= 1.0;
                return self.glide_to(panel, offset);
            }
            Message::InfoTab(tab) => {
                self.settings.info_tab = tab;
                return self.show_info_top();
            }
            Message::InfoItem(item) => {
                self.settings.info_item = item;
                return self.show_info_top();
            }
            Message::Tick => return self.tick(),
            Message::Window(id, event) => return self.window_event(id, event),
            Message::Shortcut(window, action) => return self.shortcut(window, action),
            Message::Mode(mode) => {
                self.system_mode = mode;
                self.use_appearance();
            }
            Message::Scale(scale) => self.use_scale(scale),
            Message::CancelQuit => self.quit_asked = false,
            Message::AskToQuit => {
                let was_held = self.quick.is_changed();
                self.save_quick();
                // macOS waited only for the cell.
                if was_held && !self.must_ask_to_quit() {
                    return iced::exit();
                }
                self.quit_asked = true;
                self.skip_next_time = false;
                return Task::batch([
                    window::minimize(self.main, false),
                    window::gain_focus(self.main),
                ]);
            }
            Message::SkipNextTime(skip) => self.skip_next_time = skip,
            Message::Quit => {
                if self.skip_next_time {
                    self.settings.ask_before_quitting = false;
                }
                // `main` writes what is not saved yet.
                return iced::exit();
            }
            Message::AskBeforeQuitting(ask) => {
                self.settings.ask_before_quitting = ask;
                self.update_quit_question();
            }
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
        let Some(cell) = drag.target(self.settings.workspace.layout()) else {
            return Task::none();
        };
        self.settings.workspace.move_to(drag.panel, cell);
        self.placed()
    }

    fn start_or_stop(&mut self) -> Task<Message> {
        if let Some(session) = self.session.as_mut().filter(|session| session.is_running()) {
            if let Some(stop) = session.stop.take() {
                let _ = stop.send(());
            }
            return Task::none();
        }
        if self.shows_setup() {
            self.popup = None;
        }
        self.save_quick();
        let of_setup = [
            Dialog::Setup,
            Dialog::Advanced,
            Dialog::Corrections,
            Dialog::Quick,
        ];
        self.dialogs.retain(|dialog| !of_setup.contains(dialog));
        self.matches.note_used();
        // Otherwise the session would caption it.
        self.pause_recording();
        self.recorder.trouble = None;
        let transcription = self.settings.transcription.clone();
        let model = transcription.model.clone();
        let name_checking = self.checks_names();
        // Start never waits for the squads, so names go unchecked if they are not there yet.
        let roster = name_checking.then(|| self.rosters.roster()).flatten();
        let names = roster.map(|roster| NameChecking {
            model: self.settings.name_checking.model.clone(),
            roster,
        });
        let checks_names = names.is_some();
        let rules = Arc::new(self.corrections.rules(self.matches.choice.as_ref()));
        let korean = match self.settings.korean_translation {
            KoreanMode::AfterCorrection if !name_checking => KoreanMode::Off,
            mode => mode,
        };
        let after_correction = korean == KoreanMode::AfterCorrection;
        // Without name checks, After correction has nothing to wait for.
        let translates = korean != KoreanMode::Off && (names.is_some() || !after_correction);
        let translating = translates.then(|| Translating {
            after_correction,
            settings: self.settings.translation.clone(),
            game: self.matches.choice.as_ref().map(|choice| Game {
                clubs: [&choice.home, &choice.away].map(|side| side.name().to_owned()),
                competition: choice
                    .game
                    .as_ref()
                    .filter(|game| game.competition != Competition::Other)
                    .map(|game| setup::competition_name(game.competition)),
            }),
            roster: self.rosters.full().map(|roster| rules.respell(roster)),
            rules: rules.clone(),
        });
        let source = self.settings.audio_source;
        let about = Arc::new(About {
            app_version: env!("CARGO_PKG_VERSION").into(),
            game: self.matches.choice.as_ref().map(|choice| recorded::Game {
                home: choice.home.name().into(),
                away: choice.away.name().into(),
                sheet: choice.sheet.as_ref().map(|s| setup::file_name(&s.path)),
            }),
            audio_source: source,
            is_replay: self.services.is_replay,
            transcription: transcription.clone(),
            name_checking: names.as_ref().map(|names| names.model.clone()),
            translation: translating.as_ref().map(|_| recorded::Translating {
                model: TRANSLATION_MODEL.into(),
                mode: korean,
                settings: self.settings.translation.clone(),
            }),
            squads: self.rosters.full().map(|full| full.clubs),
            auto_correction: self
                .matches
                .choice
                .iter()
                .flat_map(|choice| [choice.home.name(), choice.away.name()])
                .map(|team| (team.to_owned(), self.corrections.of(team)))
                .collect(),
        });
        let record = self.settings.record.then(|| about.clone());
        let started = self.services.sessions.start(
            source,
            transcription,
            names,
            translating,
            rules.clone(),
            record,
        );
        let snapshot = started.snapshots.borrow().clone();
        let id = snapshot.session;
        let mut pages = Pages::default();
        pages.set_every(self.settings.clear_every());
        self.session = Some(Session {
            snapshot,
            checked: None,
            stop: Some(started.stop),
            listening_since: None,
            elapsed: 0,
            model,
            match_name: self.matches.choice.as_ref().map(Choice::name),
            name_checking,
            checks_names,
            rosters: started.rosters,
            record: started.record,
            about,
            korean,
            pages,
            players: self.rosters.roster().map(|roster| rules.respell(roster)),
            marks: HashMap::new(),
            tail_marks: Vec::new(),
        });
        self.highlighted = None;
        self.reading = [AT_LATEST; 3];
        self.glides = [const { None }; 3];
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
        self.collect_reports()
    }

    fn must_ask_to_quit(&self) -> bool {
        self.is_running() && self.settings.ask_before_quitting
    }

    fn update_quit_question(&self) {
        // With a cell to save, quitting goes through the app as well.
        quit::set_question(self.must_ask_to_quit() || self.quick.is_changed());
    }

    fn use_appearance(&mut self) {
        self.display.mode = match self.settings.appearance {
            Appearance::Light => Mode::Light,
            Appearance::Dark => Mode::Dark,
            Appearance::MatchMacos if self.system_mode == Mode::Dark => Mode::Dark,
            Appearance::MatchMacos => Mode::Light,
        };
        self.symbols = Symbols::new(self.display);
    }

    fn use_scale(&mut self, scale: f32) {
        self.display.scale = scale;
        self.symbols = Symbols::new(self.display);
    }

    /// The dialog stays in the middle, so each side moves half as far as its size changes.
    fn resize_to(&mut self, pointer: Point) {
        let Some(resize) = &mut self.resize else {
            return;
        };
        let moved = pointer - *resize.pressed_at.get_or_insert(pointer);
        if moved == Vector::ZERO {
            // A click keeps the saved size, which can be larger than the window has room for.
            return;
        }
        let Resize { dialog, from, .. } = *resize;
        let size = (from.width + 2.0 * moved.x, from.height + 2.0 * moved.y);
        *saved_size(&mut self.settings.windows, dialog) = Some(size);
        // Kept within its limits, so that the next drag begins where this one ends.
        let fitting = self.dialog_size(dialog);
        *saved_size(&mut self.settings.windows, dialog) = Some((fitting.width, fitting.height));
    }

    /// Saves the connection fields, uses them, and asks oMLX for its models as the test.
    fn save_and_test(&mut self) -> Task<Message> {
        let Some(address) = self.draft.address() else {
            self.connection_problem =
                Some("The port must be a number from 1 to 65535. Nothing was saved.".into());
            return Task::none();
        };
        let mut tasks = Vec::new();
        if !self.draft.key.0.is_empty() {
            let Some(key) = ServiceKeyText::new(&self.draft.key.0) else {
                self.connection_problem = Some(
                    "The key can hold only English letters, digits and symbols. Nothing was saved."
                        .into(),
                );
                return Task::none();
            };
            self.services.connection.key.set(Some(key));
            tasks.push(self.save_key());
        }
        self.settings.omlx = address;
        tasks.push(self.connect());
        self.notice = Some(Notice {
            text: "Testing…".into(),
            failed: false,
        });
        let attempt = self.attempt;
        let models = self.services.connection.service.speech_models();
        tasks.push(Task::perform(models, move |result| {
            Message::Tested(attempt, result)
        }));
        Task::batch(tasks)
    }

    /// Asks for the day's matches if Match setup is shown and they are not there yet.
    fn open_matches(&mut self) -> Task<Message> {
        if !self.shows_setup() {
            return Task::none();
        }
        let request = self.matches.open(Timestamp::now());
        request.map_or_else(Task::none, |request| {
            Task::perform(request, Message::Matches)
        })
    }

    /// `None` goes back to the config key.
    fn use_highlightly_key(&mut self, key: Option<ServiceKeyText>) -> Task<Message> {
        self.highlightly_draft = Typed::default();
        self.highlightly_key_unusable = false;
        let service = self.services.highlightly_key.clone();
        service.set(key);
        self.matches.set_key(service.in_use().as_ref());
        self.info.try_again();
        Task::perform(
            async move { service.save().is_ok() },
            Message::HighlightlyKeySaved,
        )
    }

    fn save_key(&self) -> Task<Message> {
        let connection = self.services.connection.clone();
        Task::perform(async move { connection.key.save().is_ok() }, |saved| {
            Message::KeySaved(saved)
        })
    }

    /// Uses the saved address and the newest key, and forgets answers from before.
    fn connect(&mut self) -> Task<Message> {
        self.services.connection.connect(self.settings.omlx);
        self.attempt += 1;
        self.draft = Draft::new(self.settings.omlx);
        self.connection_problem = None;
        self.notice = None;
        self.models = None;
        self.text_models = None;
        self.service = None;
        self.checking_service = false;
        self.check_service()
    }

    fn tested(&mut self, result: Result<Vec<String>, RequestFailure>) -> Task<Message> {
        let (text, shown) = match result {
            Ok(models) => {
                self.models = Some(models);
                ("Connected to oMLX.".to_owned(), SUCCESS_SHOWN)
            }
            Err(failure) => {
                let source = self.services.connection.key.source();
                let problem = settings::failure(failure, source, self.settings.omlx);
                self.connection_problem = Some(problem.clone());
                (problem, FAILURE_SHOWN)
            }
        };
        self.notice = Some(Notice {
            text,
            failed: self.connection_problem.is_some(),
        });
        let attempt = self.attempt;
        Task::perform(async move { tokio::time::sleep(shown).await }, move |()| {
            Message::HideNotice(attempt)
        })
    }

    fn tick(&mut self) -> Task<Message> {
        let reports = self.collect_reports();
        if let Some(session) = &mut self.session
            && let Some(since) = session.listening_since
            && session.is_running()
        {
            session.elapsed = since.elapsed().as_secs() as u32;
        }
        let delay = Duration::from_secs(self.settings.info_delay.into());
        let (clock, now) = (self.status.now(), Timestamp::now());
        self.info.advance(clock, delay);
        self.live.advance(clock, delay, now);
        let info = self.info.poll(now);
        let info = info.map_or_else(Task::none, |request| Task::perform(request, Message::Info));
        let live = self.live.poll(self.info.times(), now);
        let live = live.map_or_else(Task::none, |request| {
            Task::perform(request, Message::LiveText)
        });
        Task::batch([reports, self.open_matches(), info, live])
    }

    /// Takes in new measurements and problems, and finds how far the problems being read moved.
    fn collect_reports(&mut self) -> Task<Message> {
        let newest = |app: &Self| {
            let problems = &app.status.problems;
            (problems.added, problems.list.front().map(|line| line.times))
        };
        let before = newest(self);
        self.status.collect();
        self.note_problems_seen();
        if newest(self) == before {
            return Task::none();
        }
        self.place_problems()
    }

    fn place_problems(&self) -> Task<Message> {
        let Some((number, _)) = self.problem_scroll.anchor else {
            return Task::none();
        };
        measure::top(status::PROBLEMS_ID, status::problem_id(number))
            .map(move |y| Message::ProblemPlaced(number, y))
    }

    fn problems_scrolled(&mut self, offset: f32) -> Task<Message> {
        self.problem_scroll.offset = offset;
        // At the top, the viewer follows the newest line.
        if offset <= 1.0 {
            self.problem_scroll.anchor = None;
            return Task::none();
        }
        let problems = &self.status.problems;
        let oldest = problems.number(problems.list.len().saturating_sub(1));
        let anchor = self.problem_scroll.anchor;
        if anchor.is_some_and(|(number, _)| number >= oldest) || problems.list.len() < 2 {
            return Task::none();
        }
        // The newest line can still grow when its problem repeats, so take the next one.
        self.problem_scroll.anchor = Some((problems.number(1), None));
        self.place_problems()
    }

    /// Keeps the text being read in place when lines above it are new or grew.
    fn problem_placed(&mut self, number: u64, y: f32) -> Task<Message> {
        let ProblemScroll { offset, anchor } = &mut self.problem_scroll;
        let Some((_, before)) = anchor.as_mut().filter(|anchor| anchor.0 == number) else {
            return Task::none();
        };
        let moved = before.replace(y).map_or(0.0, |before| y - before);
        if moved == 0.0 {
            return Task::none();
        }
        *offset += moved;
        let to = AbsoluteOffset { x: 0.0, y: *offset };
        scroll_to(status::PROBLEMS_ID, to)
    }

    /// Keeps the text being read in place when newer lines arrive above it.
    fn info_scrolled(&mut self, offset: f32, height: f32) -> Task<Message> {
        let before = self.info_scroll;
        let lines = info::lines_above(self);
        self.info_scroll = InfoScroll {
            offset,
            height,
            lines,
        };
        // At the top, the viewer follows the newest line.
        if lines <= before.lines || before.offset <= 1.0 || height <= before.height {
            return Task::none();
        }
        let y = offset + height - before.height;
        self.info_scroll.offset = y;
        scroll_to(INFO_ID, AbsoluteOffset { x: 0.0, y })
    }

    fn show_info_top(&mut self) -> Task<Message> {
        self.info_scroll = InfoScroll::default();
        scroll_to(INFO_ID, AbsoluteOffset { x: 0.0, y: 0.0 })
    }

    /// Whether the viewer can see how oMLX is.
    fn shows_service(&self) -> bool {
        self.screen == Screen::Status
            || self.dialog() == Some(Dialog::Settings)
                && self.settings_page == SettingsPage::General
    }

    /// Refreshes what the open page shows about oMLX.
    fn opened(&mut self, entered: bool) -> Task<Message> {
        if entered {
            self.draft = Draft::new(self.settings.omlx);
            self.connection_problem = None;
        }
        let service = if self.shows_service() {
            self.check_service()
        } else {
            Task::none()
        };
        // Status can be behind Settings.
        if self.dialog() != Some(Dialog::Settings) {
            return service;
        }
        let (attempt, connection) = (self.attempt, &self.services.connection.service);
        let models = match self.settings_page {
            SettingsPage::Transcribe => Task::perform(connection.speech_models(), move |result| {
                Message::Models(attempt, result)
            }),
            SettingsPage::NameChecking | SettingsPage::Translate => {
                Task::perform(connection.text_models(), move |result| {
                    Message::TextModels(attempt, result)
                })
            }
            SettingsPage::General | SettingsPage::Appearance | SettingsPage::KeyboardShortcuts => {
                Task::none()
            }
        };
        Task::batch([service, models])
    }

    /// Asks the model service how it is, one request at a time.
    fn check_service(&mut self) -> Task<Message> {
        if std::mem::replace(&mut self.checking_service, true) {
            return Task::none();
        }
        let attempt = self.attempt;
        Task::perform(self.status.service.status(), move |service| {
            Message::Service(attempt, service)
        })
    }

    fn note_problems_seen(&mut self) {
        if self.screen == Screen::Status && self.status_page == StatusPage::Problems {
            self.status.problems.new = 0;
        }
    }

    fn show_or_hide(&mut self, panel: Panel, show: bool) {
        if show {
            self.settings.workspace.show(panel);
        } else {
            self.settings.workspace.hide(panel);
        }
    }

    /// Opens and closes windows to match the workspace after a panel changed place.
    fn placed(&mut self) -> Task<Message> {
        let mut tasks = Vec::new();
        for panel in Panel::ALL {
            let open = self.floating.iter().find(|(_, p)| **p == panel);
            match (
                open.map(|(id, _)| *id),
                self.settings.workspace.is_floating(panel),
            ) {
                (Some(id), false) => {
                    self.floating.remove(&id);
                    tasks.push(window::close(id));
                }
                (None, true) => {
                    let frame = self.settings.windows.panels[panel as usize];
                    let size = size_of(frame, FLOATING_SIZE, FLOATING_MIN_SIZE);
                    let position = frame.position.map(|(x, y)| {
                        displays::reachable(Point::new(x, y), size, &displays::all())
                    });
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
        self.glides = [const { None }; 3];
        let scrolls = Panel::CAPTIONS.into_iter().map(|panel| {
            let Reading {
                following, offset, ..
            } = self.reading[panel as usize];
            if following {
                snap_to_end(list_id(panel))
            } else {
                scroll_to(list_id(panel), AbsoluteOffset { x: 0.0, y: offset })
            }
        });
        Task::batch(scrolls).chain(Task::done(Message::Settled))
    }

    /// Keeps a panel at its newest caption unless the viewer scrolled up. Iced reports the offset
    /// also when only the text changed its height.
    fn scrolled(&mut self, panel: Panel, offset: f32, below: f32) -> Task<Message> {
        let reading = &mut self.reading[panel as usize];
        reading.end = offset + below;
        if self.settling {
            return Task::none();
        }
        let glide = &mut self.glides[panel as usize];
        if let Some(glide) = glide.as_mut().filter(|glide| glide.has_sent(offset)) {
            if reading.following {
                reading.offset = reading.end;
                glide.aim(reading.end, Instant::now());
            }
            return Task::none();
        }
        // The viewer scrolled, which ends a scroll of the app.
        if let Some(glide) = glide.take() {
            reading.offset = glide.last();
        }
        if below <= 1.0 {
            reading.following = true;
        } else if offset < reading.offset - 0.5 {
            // New captions and resizing never reduce the offset, so the viewer scrolled up.
            reading.following = false;
        }
        reading.offset = offset;
        let Reading { following, end, .. } = *reading;
        if !following {
            Task::none()
        } else if below > 1.0 {
            self.glide_to(panel, end)
        } else if (self.is_motion_reduced)() {
            Task::none()
        } else {
            // After `snap_to_end`, Iced holds a panel at its end, so new captions would jump.
            scroll_to(list_id(panel), AbsoluteOffset { x: 0.0, y: offset })
        }
    }

    fn glide_to(&mut self, panel: Panel, target: f32) -> Task<Message> {
        let reading = &mut self.reading[panel as usize];
        let glide = self.glides[panel as usize].take();
        let from = glide.map_or(reading.offset, |glide| glide.last());
        reading.offset = target;
        if (self.is_motion_reduced)() && reading.following {
            return snap_to_end(list_id(panel));
        }
        if (self.is_motion_reduced)() || (target - from).abs() < 1.0 {
            let to = AbsoluteOffset { x: 0.0, y: target };
            return scroll_to(list_id(panel), to);
        }
        self.glides[panel as usize] = Some(Glide::new(from, target, Instant::now()));
        Task::none()
    }

    /// Moves every scroll in progress on.
    fn glide(&mut self, now: Instant) -> Task<Message> {
        let mut tasks = Vec::new();
        for panel in Panel::CAPTIONS {
            let slot = &mut self.glides[panel as usize];
            let Some(glide) = slot else {
                continue;
            };
            let (y, is_done) = glide.step(now);
            if is_done {
                *slot = None;
            }
            tasks.push(scroll_to(list_id(panel), AbsoluteOffset { x: 0.0, y }));
        }
        Task::batch(tasks)
    }

    fn window_event(&mut self, id: window::Id, event: window::Event) -> Task<Message> {
        if id == self.main {
            match event {
                window::Event::Resized(size) => {
                    self.main_size = size;
                    self.settings.windows.main.size = Some((size.width, size.height));
                }
                window::Event::Moved(position) => {
                    self.settings.windows.main.position = Some((position.x, position.y));
                }
                window::Event::Rescaled(scale) => self.use_scale(scale),
                window::Event::Opened { .. } => quit::install(),
                window::Event::CloseRequested if self.must_ask_to_quit() => {
                    return self.update(Message::AskToQuit);
                }
                window::Event::CloseRequested => {
                    self.save_quick();
                    return iced::exit();
                }
                _ => {}
            }
            return Task::none();
        }
        let Some(panel) = self.floating.get(&id).copied() else {
            return Task::none();
        };
        let frame = &mut self.settings.windows.panels[panel as usize];
        match event {
            window::Event::Opened { position, size } => {
                frame.position = position.map(|p| (p.x, p.y)).or(frame.position);
                frame.size = Some((size.width, size.height));
                self.restore_scroll()
            }
            window::Event::Moved(position) => {
                frame.position = Some((position.x, position.y));
                Task::none()
            }
            window::Event::Resized(size) => {
                frame.size = Some((size.width, size.height));
                Task::none()
            }
            window::Event::Closed => {
                self.floating.remove(&id);
                self.settings.workspace.hide(panel);
                Task::none()
            }
            _ => Task::none(),
        }
    }

    fn shortcut(&mut self, window: window::Id, action: Action) -> Task<Message> {
        if action == Action::Escape {
            if let Some(Resize { dialog, saved, .. }) = self.resize.take() {
                *saved_size(&mut self.settings.windows, dialog) = saved;
            } else if self.drag.take().is_none() && self.popup.take().is_none() {
                if self.quit_asked {
                    self.quit_asked = false;
                } else if self.dialog().is_some() {
                    return self.update(Message::CloseDialog);
                }
            }
            return Task::none();
        }
        if self.quit_asked {
            return Task::none();
        }
        let message = match action {
            Action::StartOrStop => Message::StartOrStop,
            Action::Show(screen) => Message::Show(screen),
            Action::OpenSettings => Message::Open(Dialog::Settings),
            Action::Toggle(panel) => Message::Toggle(panel),
            Action::LargerCaptions => Message::CaptionSize(self.settings.caption_size + 2),
            Action::SmallerCaptions => Message::CaptionSize(self.settings.caption_size - 2),
            // Closing the main window would quit the app.
            Action::ClosePanel => match self.floating.get(&window) {
                Some(panel) => Message::Hide(*panel),
                None => return Task::none(),
            },
            Action::Minimize => return window::minimize(window, true),
            Action::NextMatch => return self.step_match(true),
            Action::PreviousMatch => return self.step_match(false),
            Action::Escape => return Task::none(),
        };
        self.update(message)
    }

    fn step_match(&mut self, is_down: bool) -> Task<Message> {
        if !self.shows_setup() || self.popup.is_some() {
            return Task::none();
        }
        let Some(row) = self.matches.step(is_down) else {
            return Task::none();
        };
        let line = setup::row_id(row.as_deref());
        let show = measure::centering_offset(setup::LIST_ID, line)
            .then(|(y, _)| scroll_to(setup::LIST_ID, AbsoluteOffset { x: 0.0, y }));
        let choose = row.map_or(Message::NoMatch, Message::ChooseMatch);
        Task::batch([self.update(choose), show])
    }
}

fn saved_size(windows: &mut Windows, dialog: Dialog) -> &mut Option<(f32, f32)> {
    match dialog {
        Dialog::Setup => &mut windows.match_setup,
        _ => &mut windows.settings,
    }
}

fn size_of(frame: Frame, first: Size, least: Size) -> Size {
    let (width, height) = frame.size.unwrap_or((first.width, first.height));
    Size::new(width.max(least.width), height.max(least.height))
}

/// A held key repeats only for the caption size. Otherwise holding ⌘R would stop the session that
/// it just started, and holding an arrow key would fetch the squads of every match.
fn pressed(event: iced::Event, status: event::Status, window: window::Id) -> Option<Message> {
    let iced::Event::Keyboard(keyboard::Event::KeyPressed {
        key,
        physical_key,
        modifiers,
        repeat,
        ..
    }) = event
    else {
        return None;
    };
    // A text field used it.
    if status == event::Status::Captured {
        return None;
    }
    // While typing Korean, the R key gives “ㄱ”, but ⌘R must still work.
    let latin = key.to_latin(physical_key);
    let key = latin.map_or(key, |latin| Key::Character(latin.to_string().into()));
    let action = shortcuts::action(&key, modifiers)?;
    let can_repeat = matches!(action, Action::LargerCaptions | Action::SmallerCaptions);
    (!repeat || can_repeat).then_some(Message::Shortcut(window, action))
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

/// What an input method is building. A text field forgets it when a click takes the focus away.
fn composed(event: iced::Event, _: event::Status, _: window::Id) -> Option<Message> {
    let event = match event {
        iced::Event::InputMethod(event) => event,
        iced::Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) => {
            return Some(Message::Pressed);
        }
        _ => return None,
    };
    match event {
        input_method::Event::Preedit(syllable, _) => {
            Some(Message::Composing(Some(Typed(syllable))))
        }
        input_method::Event::Closed => Some(Message::Composing(None)),
        _ => None,
    }
}

/// A time in seconds since 1970, in the time zone of this Mac.
fn local_time(at: i64, format: &str) -> String {
    let at = Timestamp::from_second(at).unwrap_or_default();
    at.to_zoned(TimeZone::system()).strftime(format).to_string()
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
pub mod tests {
    use super::*;
    use crate::domain::corrections::Rules;
    use iced::keyboard::key::Named;

    use crate::app::connection::{KeySource, tests::Memory};
    use crate::app::match_info::tests::Stub;
    use crate::app::match_list::tests::Script;
    use crate::app::session::{AudioInput, AudioInputs, Recognition, Recognizer};
    use crate::app::settings::{Address, SettingsStore, Transcription};
    use crate::app::status::ModelService;
    use crate::domain::status::Problem;

    struct Unsaved;

    impl SettingsStore for Unsaved {
        fn load(&self) -> Settings {
            Settings::default()
        }

        fn save(&self, _: &Settings) -> std::io::Result<()> {
            Ok(())
        }
    }

    pub(super) fn app() -> App {
        app_with(Arc::new(Stub::default()))
    }

    fn app_with(info: Arc<dyn InfoSource>) -> App {
        let names = Arc::new(crate::app::name_checking::tests::Script::default());
        let reporter = Status::new(Arc::new(Nothing)).1;
        let notes = Arc::new(recorded::tests::Notes::default());
        let sessions = Sessions::new(
            Arc::new(Nothing),
            Arc::new(Nothing),
            names,
            reporter,
            notes.clone(),
        );
        let key = || Arc::new(ServiceKey::new(Arc::new(Memory::default()), None));
        let connection = Connection {
            service: Arc::new(Nothing),
            key: key(),
        };
        let services = Services {
            saver: Arc::new(Saver::new(Arc::new(Unsaved))),
            sessions: Arc::new(sessions),
            connection: Arc::new(connection),
            links: Arc::new(Nothing),
            match_source: Arc::new(Script::default()),
            info_source: info,
            live_source: Arc::new(live_text::tests::Stub::default()),
            roster_source: Arc::new(rosters::tests::Stub::default()),
            roster_store: Arc::new(rosters::tests::Stub::default()),
            sheets: Arc::new(rosters::tests::Stub::default()),
            correction_store: Arc::new(crate::app::corrections::tests::Memory::default()),
            highlightly_key: key(),
            recorder: notes,
            library: Arc::new(recordings::tests::Disk),
            player: Rc::new(recordings::tests::Deck::default()),
            is_replay: false,
            set_aside: Vec::new(),
        };
        let status = Status::new(Arc::new(Nothing)).0;
        let mut app = App::new(window::Id::unique(), services, Settings::default(), status);
        // The setting of this Mac must not matter.
        app.is_motion_reduced = || false;
        app.stop_composing = || {};
        app
    }

    /// A session that never leaves Starting by itself.
    struct Nothing;

    impl Links for Nothing {
        fn show_logs(&self) {}

        fn show_saved(&self) {}

        fn show_audio_setting(&self, _: AudioSource) {}

        fn open(&self, _: &str) {}
    }

    impl AudioInputs for Nothing {
        fn open(&self, _: AudioSource) -> Pending<Result<AudioInput, Failure>> {
            Box::pin(std::future::pending())
        }
    }

    impl Recognizer for Nothing {
        fn check(&self, _: &Transcription) -> Pending<Result<(), Failure>> {
            Box::pin(std::future::pending())
        }

        fn start(&self, _: u64, _: &Transcription) -> Recognition {
            unreachable!()
        }
    }

    impl ModelService for Nothing {
        fn status(&self) -> Pending<Result<ServiceStatus, Failure>> {
            Box::pin(std::future::pending())
        }

        fn speech_models(&self) -> Pending<Result<Vec<String>, RequestFailure>> {
            Box::pin(std::future::pending())
        }

        fn text_models(&self) -> Pending<Result<Vec<String>, RequestFailure>> {
            Box::pin(std::future::pending())
        }

        fn connect(&self, _: Address, _: Option<&ServiceKeyText>) {}
    }

    pub(super) fn reach(app: &mut App, state: State) {
        let mut snapshot = app.session.as_ref().unwrap().snapshot.clone();
        snapshot.state = state;
        send(app, [Message::Snapshot(snapshot.session, snapshot)]);
    }

    pub(super) fn send(app: &mut App, messages: impl IntoIterator<Item = Message>) {
        for message in messages {
            let _ = app.update(message);
        }
    }

    fn press(app: &mut App, key: Key, modifiers: keyboard::Modifiers) {
        if let Some(action) = shortcuts::action(&key, modifiers) {
            send(app, [Message::Shortcut(app.main, action)]);
        }
    }

    #[tokio::test]
    async fn new_live_posts_do_not_move_the_text_being_read() {
        use crate::domain::live_text::tests::post;
        let club = |id| Side::Club(crate::domain::clubs::by_id(id).unwrap());
        let choice = Choice {
            home: club("arsenal"),
            away: club("everton"),
            game: None,
            sheet: None,
        };
        let stub = Arc::new(live_text::tests::Stub::default());
        *stub.has_blog.lock().unwrap() = true;
        let mut app = app();
        app.settings.info_tab = InfoTab::LiveText;
        app.settings.match_info = true;
        app.matches.choice = Some(choice.clone());
        app.live = LiveText::new(stub.clone());
        app.live.follow(Some(&choice));
        // Reading 100 below the top, and then again at the top.
        for (offset, expected) in [(100.0, 150.0), (0.0, 0.0)] {
            for (second, posts) in [(0, vec!["a"]), (60, vec!["b", "a"])] {
                let at = |id: &str| i64::from(id.as_bytes()[0]) + 1_800_000_000;
                let posts = posts.into_iter().map(|id| post(id, at(id), id)).collect();
                *stub.posts.lock().unwrap() = posts;
                let now = Timestamp::from_second(1_800_000_100 + second).unwrap();
                let clock = Duration::from_secs(second as u64);
                while let Some(request) = app.live.poll(Default::default(), now) {
                    app.live.received(request.await, clock, now);
                }
                app.live.advance(clock, Duration::ZERO, now);
                // Iced reports the taller content at the old offset.
                let height = 500.0 + 50.0 * info::lines_above(&app) as f32;
                send(&mut app, [Message::InfoScrolled(offset, height)]);
            }
            assert_eq!(app.info_scroll.offset, expected);
            app.info_scroll = InfoScroll::default();
            app.live.follow(None);
            app.live.follow(Some(&choice));
        }
    }

    #[test]
    fn start_never_waits_for_a_squad_or_a_match_sheet() {
        let mut app = app();
        let club = |id| crate::domain::clubs::by_id(id).unwrap();
        let choose = [
            Message::ChooseClub(0, club("arsenal")),
            Message::ChooseClub(1, club("everton")),
        ];
        send(&mut app, choose);
        assert!(app.rosters.is_loading);
        let asked_for = app.matches.choice.clone();
        send(&mut app, [Message::StartOrStop]);
        assert!(app.is_running());
        // A sheet that arrives now does not change the clubs of the session.
        let clubs = ["A", "B"].map(|name| crate::domain::roster::tests::roster(name, Vec::new()));
        let path = PathBuf::from("sheet.yaml");
        send(
            &mut app,
            [Message::Sheet(Box::new(asked_for.clone()), path, Ok(clubs))],
        );
        assert_eq!(app.matches.choice, asked_for);
    }

    #[test]
    fn a_match_sheet_is_used_unless_a_newer_choice_was_made() {
        let mut app = app();
        let clubs = ["Arsenal", "Wrexham"];
        let clubs = clubs.map(|name| crate::domain::roster::tests::roster(name, Vec::new()));
        let path = PathBuf::from("sheet.yaml");
        let sheet = Message::Sheet(Box::new(None), path.clone(), Ok(clubs));
        send(&mut app, [sheet.clone()]);
        assert_eq!(
            app.matches.choice.as_ref().unwrap().name(),
            "Arsenal – Wrexham"
        );
        assert!(app.rosters.roster().is_some());
        assert_eq!(app.settings.last_sheet, Some(path.clone()));
        // The answer about an earlier choice comes late.
        send(&mut app, [Message::UseLast, Message::ChooseClubs, sheet]);
        let broken = Message::Sheet(
            Box::new(app.matches.choice.clone()),
            path,
            Err(SheetProblem::SameTeam),
        );
        send(&mut app, [broken]);
        assert!(app.sheet_problem.is_some());
        assert!(app.rosters.roster().is_some(), "the one in use stays");
        send(&mut app, [Message::NoMatch]);
        assert!(app.rosters.roster().is_none());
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
        assert!(app.settings.workspace.is_visible(Panel::Corrected));
        assert!(app.settings.workspace.is_visible(Panel::Korean));
        send(&mut app, [Message::NameChecking(false)]);
        assert_eq!(app.settings.korean_translation, KoreanMode::Off);
        assert!(!app.settings.workspace.is_visible(Panel::Corrected));
        assert!(!app.settings.workspace.is_visible(Panel::Korean));
    }

    fn sheet() -> Message {
        let names = [["Erling Haaland"], ["Joshua Zirkzee"]];
        let clubs = [("Arsenal", names[0]), ("Wrexham", names[1])].map(|(club, names)| {
            use crate::domain::roster::tests::{person, roster};
            roster(club, names.map(|name| person(name, "", "")).to_vec())
        });
        Message::Sheet(Box::new(None), PathBuf::from("sheet.yaml"), Ok(clubs))
    }

    #[test]
    fn names_are_checked_only_with_a_match_and_its_squads() {
        let mut app = app();
        let checks = |app: &App| {
            let session = app.session.as_ref().unwrap();
            (session.name_checking, session.snapshot.checks.is_some())
        };
        let after_correction = Message::Korean(KoreanMode::AfterCorrection);
        send(&mut app, [Message::NameChecking(true), after_correction]);
        // The saved choices stay, because the match list can still be loading.
        send(&mut app, [Message::StartOrStop]);
        assert_eq!(checks(&app), (false, false));
        assert_eq!(app.session.as_ref().unwrap().korean, KoreanMode::Off);
        let translates = |app: &App| {
            let session = app.session.as_ref().unwrap();
            session.snapshot.translations.is_some()
        };
        assert!(!translates(&app));
        assert!(app.settings.name_checking.is_on);
        reach(&mut app, State::Ended(Outcome::Stopped));

        send(&mut app, [sheet(), Message::StartOrStop]);
        assert_eq!(checks(&app), (true, true));
        let session = app.session.as_ref().unwrap();
        assert_eq!(session.korean, KoreanMode::AfterCorrection);
        assert!(translates(&app));
        reach(&mut app, State::Ended(Outcome::Stopped));

        send(&mut app, [Message::NoMatch]);
        let kept = app.settings.korean_translation;
        assert_eq!(kept, KoreanMode::AfterCorrection);
        assert!(app.settings.workspace.is_visible(Panel::Korean));
        send(&mut app, [Message::StartOrStop]);
        assert_eq!(app.session.as_ref().unwrap().korean, KoreanMode::Off);
        reach(&mut app, State::Ended(Outcome::Stopped));
        // Squads that are still loading do not hold up Start.
        let club = |id| crate::domain::clubs::by_id(id).unwrap();
        let choose = [
            Message::ChooseClub(0, club("arsenal")),
            Message::ChooseClub(1, club("everton")),
            Message::StartOrStop,
        ];
        send(&mut app, choose);
        assert!(app.is_running());
        assert_eq!(checks(&app), (true, false));
        // From transcription needs no squads, and After correction does.
        for (mode, expected) in [
            (KoreanMode::FromTranscription, true),
            (KoreanMode::AfterCorrection, false),
        ] {
            reach(&mut app, State::Ended(Outcome::Stopped));
            send(&mut app, [Message::Korean(mode), Message::StartOrStop]);
            assert_eq!(app.session.as_ref().unwrap().korean, mode);
            assert_eq!(translates(&app), expected);
        }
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
        assert!(!app.settings.name_checking.is_on);
        assert_eq!(app.settings.korean_translation, KoreanMode::Off);
        assert_eq!(app.settings.audio_source, AudioSource::SystemAudio);
        assert!(app.settings.match_info);
        reach(&mut app, State::Listening);
        send(
            &mut app,
            [Message::StartOrStop, Message::NameChecking(true)],
        );
        assert!(!app.settings.name_checking.is_on, "still finishing");
        reach(&mut app, State::Ended(Outcome::Stopped));
        send(&mut app, [Message::NameChecking(true)]);
        assert!(app.settings.name_checking.is_on);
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
        assert_eq!(app.settings.workspace.cell_of(Panel::English), Some(0));
        drag_english_right(&mut app);
        send(&mut app, [Message::PointerReleased]);
        assert_eq!(app.settings.workspace.cell_of(Panel::English), Some(1));
        assert_eq!(app.settings.workspace.cell_of(Panel::Korean), Some(0));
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
    fn damaged_files_are_reported_over_match_setup() {
        let mut services = app().services;
        services.set_aside.push(SetAside {
            lost: crate::app::storage::Lost::Everything,
            file: "comment-smash.damaged-1.sqlite3".into(),
        });
        let status = Status::new(Arc::new(Nothing)).0;
        let mut app = App::new(window::Id::unique(), services, Settings::default(), status);
        assert_eq!(app.dialog(), Some(Dialog::SetAside));
        assert!(
            app.matches.open(Timestamp::now()).is_some(),
            "not asked yet"
        );
        send(&mut app, [Message::CloseDialog]);
        assert_eq!(app.dialog(), Some(Dialog::Setup));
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
        assert!(app.floating.is_empty() && !app.settings.workspace.is_visible(Panel::English));
        send(&mut app, [Message::Toggle(Panel::English)]);
        assert!(app.settings.workspace.is_floating(Panel::English));
        assert_eq!(app.settings.windows.panels[0].position, Some((40.0, 60.0)));
        send(&mut app, [Message::Dock(Panel::English)]);
        assert!(app.floating.is_empty());
    }

    #[test]
    fn escape_closes_the_help_message_before_the_dialog() {
        let mut app = app();
        let help = Popup::Help(Topic::InfoDelay, Rectangle::default());
        send(
            &mut app,
            [Message::Open(Dialog::More), Message::Popup(help)],
        );
        let none = keyboard::Modifiers::empty();
        press(&mut app, Key::Named(Named::Escape), none);
        assert!(app.popup.is_none());
        assert_eq!(app.dialog(), Some(Dialog::More));
        press(&mut app, Key::Named(Named::Escape), none);
        assert_ne!(app.dialog(), Some(Dialog::More));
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

    /// A session with captions at these seconds, all checked and translated up to `finished`.
    fn show_captions(app: &mut App, seconds: &[u64], finished: usize) {
        use crate::domain::captions::Caption;
        use crate::domain::session::{Checks, Translations};
        let mut snapshot = app.session.as_ref().unwrap().snapshot.clone();
        let captions = seconds.iter().map(|second| Caption {
            start: second * crate::domain::audio::SAMPLE_RATE,
            text: format!("A goal at {second}").into(),
            confirmed: true,
            gap_before: None,
        });
        snapshot.captions = captions.collect();
        let count = seconds.len();
        let mut checks = Checks::default();
        checks.list.resize(finished.min(count), Check::Kept);
        checks.list.resize(count, Check::Waiting);
        let mut translations = Translations::default();
        let korean = Translated::Korean(Rules::default().correct_korean("골"));
        translations.list.resize(finished.min(count), korean);
        translations.list.resize(count, Translated::Waiting);
        snapshot.checks = Some(checks);
        snapshot.translations = Some(translations);
        send(app, [Message::Snapshot(snapshot.session, snapshot)]);
    }

    fn firsts(app: &App) -> [usize; 3] {
        let pages = &app.session.as_ref().unwrap().pages;
        [0, 1, 2].map(|panel| pages.visible(panel).start)
    }

    #[test]
    fn panels_clear_when_their_captions_are_ready_and_go_on_following() {
        let mut app = app();
        send(&mut app, [Message::StartOrStop]);
        show_captions(&mut app, &[0, 50, 110], 3);
        send(&mut app, [Message::Scrolled(Panel::English, 900.0, 0.0)]);
        assert!(!app.settling);
        show_captions(&mut app, &[0, 50, 110, 121], 2);
        assert_eq!(firsts(&app), [2, 0, 0]);
        // What Iced says about the shorter list is not the viewer scrolling up.
        assert!(app.settling);
        send(&mut app, [Message::Scrolled(Panel::English, 0.0, 0.0)]);
        send(&mut app, [Message::Settled]);
        send(&mut app, [Message::Scrolled(Panel::English, 0.0, 40.0)]);
        assert!(app.reading[0].following);
        show_captions(&mut app, &[0, 50, 110, 121], 4);
        assert_eq!(firsts(&app), [2, 2, 2]);
        // The last page stays after Stop.
        reach(&mut app, State::Ended(Outcome::Stopped));
        assert_eq!(firsts(&app), [2, 2, 2]);
        send(&mut app, [Message::StartOrStop]);
        assert_eq!(firsts(&app), [0, 0, 0]);
    }

    #[test]
    fn a_panel_scrolled_up_clears_only_at_its_end() {
        let mut app = app();
        send(&mut app, [Message::StartOrStop]);
        show_captions(&mut app, &[0, 50], 2);
        send(&mut app, [Message::Scrolled(Panel::English, 300.0, 0.0)]);
        send(&mut app, [Message::Scrolled(Panel::English, 100.0, 200.0)]);
        show_captions(&mut app, &[0, 50, 130], 3);
        assert_eq!(firsts(&app), [0, 1, 1]);
        send(
            &mut app,
            [Message::Settled, Message::Latest(Panel::English)],
        );
        assert_eq!(firsts(&app), [1, 1, 1]);
    }

    #[test]
    fn clearing_can_change_during_a_session() {
        let mut app = app();
        send(&mut app, [Message::StartOrStop]);
        show_captions(&mut app, &[0, 50, 130], 3);
        assert_eq!(firsts(&app), [1, 1, 1]);
        send(&mut app, [Message::ClearCaptions(false)]);
        assert_eq!(firsts(&app), [0, 0, 0]);
        send(&mut app, [Message::ClearSeconds(300)]);
        send(&mut app, [Message::ClearCaptions(true)]);
        assert_eq!(firsts(&app), [0, 0, 0]);
        // Restore works on this page during a session.
        send(&mut app, [Message::Restore(SettingsPage::Appearance)]);
        assert_eq!(app.settings.clear_seconds, 120);
        assert_eq!(firsts(&app), [1, 1, 1]);
    }

    #[test]
    fn simple_begins_a_page_with_a_confirmed_word() {
        use crate::domain::captions::Tail;
        let mut app = app();
        send(&mut app, [Message::StartOrStop]);
        send(&mut app, [Message::CaptionStyle(CaptionStyle::Simple)]);
        show_captions(&mut app, &[0, 50], 2);
        let mut snapshot = app.session.as_ref().unwrap().snapshot.clone();
        for (confirmed, expected) in [("", 0), ("And", 1)] {
            snapshot.tail = Some(Tail {
                start: 130 * crate::domain::audio::SAMPLE_RATE,
                confirmed: confirmed.into(),
                provisional: "now".into(),
                gap_before: None,
            });
            let message = Message::Snapshot(snapshot.session, snapshot.clone());
            send(&mut app, [message]);
            assert_eq!(firsts(&app)[0], expected);
        }
    }

    #[test]
    fn vivid_searches_what_is_on_screen() {
        let mut app = app();
        send(&mut app, [Message::StartOrStop]);
        show_captions(&mut app, &[0, 50, 130], 3);
        let marks = |app: &App| app.session.as_ref().unwrap().marks.clone();
        assert!(marks(&app).is_empty());
        send(&mut app, [Message::CaptionStyle(CaptionStyle::Vivid)]);
        let found = marks(&app);
        assert!(!found.contains_key("A goal at 0"));
        assert_eq!(found["A goal at 130"].len(), 1);
        assert_eq!(found["골"].len(), 1);
        send(&mut app, [Message::ClearCaptions(false)]);
        assert!(marks(&app).contains_key("A goal at 0"));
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
        assert!(!app.checking_service);
        send(&mut app, [Message::Show(Screen::Status)]);
        assert!(app.checking_service);
        let gone = Err(Failure::ServiceUnreachable);
        send(&mut app, [Message::Service(0, gone.clone())]);
        assert!(!app.checking_service && app.service == Some(gone));
    }

    #[test]
    fn command_numbers_open_screens_and_option_command_numbers_toggle_panels() {
        let mut app = app();
        let number = |n: &str| Key::Character(n.into());
        let both = keyboard::Modifiers::COMMAND | keyboard::Modifiers::ALT;
        for (n, screen) in [
            ("2", Screen::Status),
            ("3", Screen::Recordings),
            ("4", Screen::Recordings), // ⌘4 does nothing
            ("1", Screen::Transcribe),
        ] {
            press(&mut app, number(n), keyboard::Modifiers::COMMAND);
            assert_eq!((app.screen, app.dialog()), (screen, None));
        }
        press(&mut app, number(","), keyboard::Modifiers::COMMAND);
        assert_eq!(app.dialog(), Some(Dialog::Settings));
        assert!(!app.settings.workspace.is_visible(Panel::Corrected));
        press(&mut app, number("2"), both);
        assert!(app.settings.workspace.is_visible(Panel::Corrected));
        assert_eq!(app.screen, Screen::Transcribe);
    }

    #[test]
    fn shortcuts_work_while_typing_korean() {
        let r = keyboard::Event::KeyPressed {
            key: Key::Character("ㄱ".into()),
            modified_key: Key::Character("ㄱ".into()),
            physical_key: keyboard::key::Physical::Code(keyboard::key::Code::KeyR),
            location: keyboard::Location::Standard,
            modifiers: keyboard::Modifiers::COMMAND,
            text: None,
            repeat: false,
        };
        let mut app = app();
        let sent = |status| pressed(iced::Event::Keyboard(r.clone()), status, app.main);
        // A text field that used the key keeps it.
        assert!(sent(event::Status::Captured).is_none());
        let sent = sent(event::Status::Ignored);
        send(&mut app, sent);
        assert!(app.is_running());
    }

    #[test]
    fn a_held_key_repeats_only_for_the_caption_size() {
        let is_sent = |key: &str, repeat| {
            let key = Key::Character(key.into());
            let event = keyboard::Event::KeyPressed {
                modified_key: key.clone(),
                key,
                physical_key: keyboard::key::Physical::Unidentified(
                    keyboard::key::NativeCode::Unidentified,
                ),
                location: keyboard::Location::Standard,
                modifiers: keyboard::Modifiers::COMMAND,
                text: None,
                repeat,
            };
            let window = window::Id::unique();
            pressed(iced::Event::Keyboard(event), event::Status::Ignored, window).is_some()
        };
        assert!(is_sent("r", false) && !is_sent("r", true));
        assert!(is_sent("=", true) && is_sent("-", true));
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
        assert_eq!(app.settings.caption_size, 36);
        for _ in 0..20 {
            press(
                &mut app,
                Key::Character("-".into()),
                keyboard::Modifiers::COMMAND,
            );
        }
        assert_eq!(app.settings.caption_size, 14);
    }

    #[test]
    fn a_new_test_replaces_the_old_one() {
        let mut app = app();
        send(&mut app, [Message::Port("9000".into())]);
        send(&mut app, [Message::Key(Typed("secret".into()))]);
        send(&mut app, [Message::SaveAndTest]);
        assert_eq!(app.settings.omlx.port, 9000);
        assert_eq!(app.services.connection.key.source(), KeySource::App);
        assert_eq!(app.draft, Draft::new(app.settings.omlx));
        let first = app.attempt;
        send(&mut app, [Message::Tested(first, Ok(vec!["a".into()]))]);
        assert!(!app.notice.as_ref().unwrap().failed);

        send(&mut app, [Message::SaveAndTest]);
        let second = app.attempt;
        let gone = Err(Failure::ServiceUnreachable);
        send(
            &mut app,
            [
                Message::HideNotice(first),
                Message::Tested(first, Ok(vec!["a".into()])),
                Message::Models(first, Ok(vec!["a".into()])),
                Message::Service(first, gone),
            ],
        );
        assert_eq!(app.notice.as_ref().unwrap().text, "Testing…");
        assert!(app.models.is_none() && app.service.is_none());
        let refused = Err(RequestFailure::KeyRefused);
        send(&mut app, [Message::Tested(second, refused)]);
        assert!(app.notice.as_ref().unwrap().failed);
        send(&mut app, [Message::HideNotice(second)]);
        assert!(app.notice.is_none() && app.connection_problem.is_some());
    }

    #[test]
    fn invalid_connection_values_change_nothing() {
        let mut app = app();
        for (port, key) in [("0", "secret"), ("9000", "키")] {
            send(
                &mut app,
                [
                    Message::Port(port.into()),
                    Message::Key(Typed(key.into())),
                    Message::SaveAndTest,
                ],
            );
            assert!(app.connection_problem.is_some() && app.notice.is_none());
            assert_eq!(app.settings, Settings::default());
            assert_eq!(app.services.connection.key.source(), KeySource::Missing);
        }
    }

    #[test]
    fn transcription_and_connection_settings_are_fixed_during_a_session() {
        let mut app = app();
        send(&mut app, [Message::StartOrStop]);
        let changes = || {
            [
                Message::Model("other".into()),
                Message::NameModel("other".into()),
                Message::WindowSeconds(6),
                Message::IntervalSeconds(2),
                Message::Translation(Translation {
                    temperature: 0.7,
                    ..Translation::default()
                }),
                Message::Port("9000".into()),
                Message::SaveAndTest,
            ]
        };
        send(&mut app, changes());
        assert_eq!(app.settings, Settings::default());
        reach(&mut app, State::Ended(Outcome::Stopped));
        send(&mut app, changes());
        assert_eq!(app.settings.transcription.window_seconds, 6);
        assert_eq!(app.settings.translation.temperature, 0.7);
        assert_eq!(app.settings.omlx.port, 9000);
        send(
            &mut app,
            [
                Message::Restore(SettingsPage::Transcribe),
                Message::Restore(SettingsPage::NameChecking),
                Message::Restore(SettingsPage::Translate),
                Message::Restore(SettingsPage::General),
            ],
        );
        assert_eq!(app.settings, Settings::default());
    }

    #[test]
    fn match_setup_opens_at_launch_and_from_the_toolbar_only() {
        let mut app = app();
        assert!(app.shows_setup() && app.matches.choice.is_none());
        press(&mut app, Key::Named(Named::Escape), Default::default());
        assert_eq!(app.dialog(), None);
        send(&mut app, [Message::Show(Screen::Transcribe)]);
        assert_eq!(app.dialog(), None);
        send(&mut app, [Message::Open(Dialog::Setup)]);
        assert!(app.shows_setup());
        send(&mut app, [Message::StartOrStop]);
        assert!(app.is_running() && app.dialog().is_none());
        send(&mut app, [Message::Open(Dialog::Setup)]);
        assert_eq!(app.dialog(), None, "the match is fixed");
        reach(&mut app, State::Ended(Outcome::Stopped));
        assert_eq!(app.dialog(), None);
        send(&mut app, [Message::Open(Dialog::Setup)]);
        assert!(app.shows_setup());
    }

    #[test]
    fn settings_open_over_anything_and_give_it_back() {
        let mut app = app();
        send(&mut app, [Message::Open(Dialog::Settings)]);
        // Opening it again does not open it twice.
        send(&mut app, [Message::Open(Dialog::Settings)]);
        assert_eq!(app.dialog(), Some(Dialog::Settings));
        press(&mut app, Key::Named(Named::Escape), Default::default());
        assert!(app.shows_setup());
        send(&mut app, [Message::StartOrStop]);
        send(&mut app, [Message::Open(Dialog::Settings)]);
        reach(&mut app, State::Listening);
        assert!(app.is_running() && app.dialog() == Some(Dialog::Settings));
        assert_eq!(app.screen, Screen::Transcribe);
        send(&mut app, [Message::CloseDialog]);
        assert!(app.is_running() && app.dialog().is_none());
    }

    #[test]
    fn a_dialog_keeps_its_size_and_fits_the_window() {
        let mut app = app();
        let main = app.main;
        assert_eq!(app.dialog_size(Dialog::Setup), DIALOG_SIZE);
        let drag = |app: &mut App, to: (f32, f32)| {
            let moved = |(x, y): (f32, f32)| Message::PointerMoved(main, Point::new(x, y));
            send(app, [Message::PressCorner(Dialog::Settings)]);
            send(app, [moved((500.0, 500.0)), moved(to)]);
            send(app, [Message::PointerReleased, moved((0.0, 0.0))]);
            app.dialog_size(Dialog::Settings)
        };
        assert_eq!(drag(&mut app, (450.0, 480.0)), Size::new(1100.0, 660.0));
        assert_eq!(app.settings.windows.settings, Some((1100.0, 660.0)));
        assert_eq!(app.dialog_size(Dialog::Setup), DIALOG_SIZE);
        assert_eq!(drag(&mut app, (0.0, 0.0)), DIALOG_MIN_SIZE);
        assert_eq!(drag(&mut app, (2000.0, 2000.0)), Size::new(1452.0, 852.0));
        // A smaller window makes it smaller, but does not change what was chosen.
        let resized = window::Event::Resized(MAIN_MIN_SIZE);
        send(&mut app, [Message::Window(main, resized)]);
        assert_eq!(app.dialog_size(Dialog::Settings), Size::new(1152.0, 652.0));
        assert_eq!(app.settings.windows.settings, Some((1452.0, 852.0)));
        // Neither does a click on the corner, or Esc during a drag.
        let moved = |x| Message::PointerMoved(main, Point::new(x, 500.0));
        send(&mut app, [Message::PressCorner(Dialog::Settings)]);
        send(&mut app, [moved(500.0), Message::PointerReleased]);
        assert_eq!(app.settings.windows.settings, Some((1452.0, 852.0)));
        send(&mut app, [Message::Open(Dialog::Settings)]);
        send(&mut app, [Message::PressCorner(Dialog::Settings)]);
        send(&mut app, [moved(500.0), moved(450.0)]);
        assert_eq!(app.dialog_size(Dialog::Settings).width, 1052.0);
        press(&mut app, Key::Named(Named::Escape), Default::default());
        send(&mut app, [moved(400.0)]);
        assert_eq!(app.settings.windows.settings, Some((1452.0, 852.0)));
        assert_eq!(app.dialog(), Some(Dialog::Settings));
    }

    #[test]
    fn a_closed_dialog_leaves_after_its_transition() {
        let mut app = app();
        send(&mut app, [Message::CloseDialog]);
        assert_eq!(app.motion.closing, Some(Dialog::Setup));
        let later = Instant::now() + Duration::from_secs(1);
        send(&mut app, [Message::Frame(later)]);
        assert!(app.motion.closing.is_none() && !app.motion.is_moving());
        app.is_motion_reduced = || true;
        send(&mut app, [Message::Open(Dialog::Settings)]);
        send(&mut app, [Message::CloseDialog]);
        assert!(app.motion.closing.is_none() && !app.motion.is_moving());
    }

    #[test]
    fn a_match_is_fixed_during_a_session_and_offered_again_later() {
        use crate::domain::clubs::by_id;
        let mut app = app();
        let club = |id| by_id(id).unwrap();
        send(
            &mut app,
            [
                Message::ChooseClubs,
                Message::ChooseClub(0, club("arsenal")),
                Message::ChooseClub(1, club("arsenal")),
            ],
        );
        assert_eq!(app.matches.choice, None);
        send(&mut app, [Message::ChooseClub(1, club("everton"))]);
        send(&mut app, [Message::StartOrStop, Message::NoMatch]);
        let session = app.session.as_ref().unwrap();
        assert_eq!(session.match_name.as_deref(), Some("Arsenal – Everton"));
        assert!(app.matches.choice.is_some());
        reach(&mut app, State::Ended(Outcome::Stopped));
        send(&mut app, [Message::NoMatch]);
        assert_eq!(app.matches.choice, None);
        let names = ["Arsenal", "Everton"].map(String::from);
        assert_eq!(app.settings.last_match, Some(names));
        send(&mut app, [Message::UseLast]);
        assert_eq!(app.matches.last, app.settings.last_clubs());
        assert_eq!(app.matches.choice.unwrap().name(), "Arsenal – Everton");
    }

    #[test]
    fn a_highlightly_key_is_used_until_it_is_removed() {
        let mut app = app();
        let source = |app: &App| app.services.highlightly_key.source();
        for bad in ["", "키"] {
            let typed = Message::HighlightlyKey(Typed(bad.into()));
            send(&mut app, [typed, Message::SaveHighlightlyKey]);
            assert!(app.highlightly_key_unusable);
            assert_eq!(source(&app), KeySource::Missing);
        }
        let typed = Message::HighlightlyKey(Typed("secret".into()));
        assert!(!format!("{typed:?}").contains("secret"));
        send(&mut app, [typed, Message::SaveHighlightlyKey]);
        assert_eq!(source(&app), KeySource::App);
        assert_eq!(app.highlightly_draft, Typed::default());
        send(&mut app, [Message::RemoveHighlightlyKey]);
        assert_eq!(source(&app), KeySource::Missing);
    }

    #[test]
    fn info_follows_the_switch_and_the_match() {
        use crate::domain::clubs::by_id;
        let mut app = app();
        let club = |id| by_id(id).unwrap();
        send(
            &mut app,
            [
                Message::ChooseClub(0, club("arsenal")),
                Message::ChooseClub(1, club("everton")),
            ],
        );
        assert!(app.info.choice().is_none());
        send(&mut app, [Message::MatchInfo(true)]);
        assert_eq!(app.info.choice().unwrap().name(), "Arsenal – Everton");
        send(&mut app, [Message::NoMatch]);
        assert!(app.info.choice().is_none());
        send(&mut app, [Message::UseLast, Message::MatchInfo(false)]);
        assert!(app.info.choice().is_none());
    }

    #[tokio::test]
    async fn captions_are_the_same_with_match_info_off_working_or_failing() {
        use crate::app::match_list::Choice;
        use crate::domain::captions::Caption;
        use crate::domain::matches::{Competition, tests::game};
        use crate::domain::web::WebFailure;
        let mut shown = Vec::new();
        for info in [None, Some(Ok([1, 0])), Some(Err(WebFailure::Unreachable))] {
            let stub = Arc::new(Stub::default());
            if let Some(score) = info {
                *stub.score.lock().unwrap() = score;
            }
            let mut app = app_with(stub.clone());
            let clubs = ["arsenal", "everton"];
            let now = Timestamp::now().as_second();
            let game = game("1", Competition::PremierLeague, clubs, now);
            app.matches.choose(Some(Choice::from_game(&game)));
            send(
                &mut app,
                [Message::MatchInfo(info.is_some()), Message::StartOrStop],
            );
            reach(&mut app, State::Listening);
            for n in 1..=3 {
                if let Some(request) = app.info.poll(Timestamp::now()) {
                    send(&mut app, [Message::Info(request.await), Message::Tick]);
                }
                let mut snapshot = app.session.as_ref().unwrap().snapshot.clone();
                snapshot.captions.push(Caption {
                    start: n * 1000,
                    text: format!("Caption {n}").into(),
                    confirmed: true,
                    gap_before: None,
                });
                send(&mut app, [Message::Snapshot(snapshot.session, snapshot)]);
            }
            assert_eq!(stub.asked.lock().unwrap().is_empty(), info.is_none());
            shown.push(app.session.unwrap().snapshot);
        }
        for other in &shown[1..] {
            assert_eq!(other.captions, shown[0].captions);
        }
    }

    #[tokio::test]
    async fn a_lineup_reaches_the_running_session_once() {
        use crate::domain::match_info::Lineup;
        use crate::domain::matches::{Competition, tests::game};
        let lineup = |club: &str| Lineup {
            formation: None,
            rows: vec![(0..11).map(|n| format!("{club} {n}")).collect()],
            substitutes: Vec::new(),
        };
        let stub = Stub {
            lineups: Some([lineup("Arsenal"), lineup("Everton")]),
            ..Stub::default()
        };
        let mut app = app_with(Arc::new(stub));
        let now = Timestamp::now();
        let clubs = ["arsenal", "everton"];
        let game = game("1", Competition::PremierLeague, clubs, now.as_second());
        let choice = Choice::from_game(&game);
        app.matches.choose(Some(choice.clone()));
        let request = app.rosters.follow(Some(&choice), now).unwrap();
        send(&mut app, [Message::Squads(request.await)]);
        let switches = [Message::MatchInfo(true), Message::NameChecking(true)];
        send(&mut app, switches);
        send(&mut app, [Message::StartOrStop]);
        let (sender, mut rosters) = mpsc::unbounded_channel();
        app.session.as_mut().unwrap().rosters = sender;
        while let Some(request) = app.info.poll(now) {
            send(&mut app, [Message::Info(request.await)]);
        }
        let roster = rosters.try_recv().unwrap();
        assert_eq!(roster.revision, 1);
        assert_eq!(roster.clubs[1].people[10].name, "Everton 10");
        assert!(rosters.try_recv().is_err());
        // A recording keeps the squads, but nothing from Highlightly.
        let about = &app.session.as_ref().unwrap().about;
        let squads = about.squads.as_ref().unwrap();
        assert!(!squads[1].people.iter().any(|one| one.name == "Everton 10"));
    }

    #[tokio::test]
    async fn vivid_keeps_its_colors_when_squads_and_lineups_arrive_late() {
        use crate::domain::match_info::Lineup;
        use crate::domain::matches::{Competition, tests::game};
        let lineup = |club: &str| Lineup {
            formation: None,
            rows: vec![(0..11).map(|n| format!("{club} {n}")).collect()],
            substitutes: Vec::new(),
        };
        for squads_first in [true, false] {
            let stub = Stub {
                lineups: Some([lineup("Arsenal"), lineup("Everton")]),
                ..Stub::default()
            };
            let mut app = app_with(Arc::new(stub));
            let now = Timestamp::now();
            let clubs = ["arsenal", "everton"];
            let game = game("1", Competition::PremierLeague, clubs, now.as_second());
            let choice = Choice::from_game(&game);
            app.matches.choose(Some(choice.clone()));
            let mut squads = app.rosters.follow(Some(&choice), now);
            send(
                &mut app,
                [
                    Message::CaptionStyle(CaptionStyle::Vivid),
                    Message::MatchInfo(true),
                    Message::StartOrStop,
                ],
            );
            show_captions(&mut app, &[0], 1);
            if squads_first {
                send(&mut app, [Message::Squads(squads.take().unwrap().await)]);
            }
            while let Some(request) = app.info.poll(now) {
                send(&mut app, [Message::Info(request.await)]);
            }
            if let Some(squads) = squads {
                send(&mut app, [Message::Squads(squads.await)]);
            }
            let session = app.session.as_ref().unwrap();
            let players = session.players.as_ref().unwrap();
            assert_eq!(players.clubs[1].people[10].name, "Everton 10");
            assert!(!session.marks["A goal at 0"].is_empty());
        }
    }

    #[test]
    fn a_chosen_appearance_ignores_macos() {
        let mut app = app();
        send(&mut app, [Message::Mode(Mode::Dark)]);
        assert_eq!(app.display.mode, Mode::Dark);
        send(&mut app, [Message::Appearance(Appearance::Light)]);
        assert_eq!(app.display.mode, Mode::Light);
        send(&mut app, [Message::Appearance(Appearance::MatchMacos)]);
        assert_eq!(app.display.mode, Mode::Dark);
    }

    #[test]
    fn times_are_short_until_an_hour() {
        assert_eq!(elapsed(62), "1:02");
        assert_eq!(elapsed(3723), "1:02:03");
    }

    #[tokio::test]
    async fn command_w_closes_only_a_floating_panel() {
        let mut app = app();
        send(&mut app, [Message::Float(Panel::English)]);
        let floating = *app.floating.keys().next().unwrap();
        let main = app.main;
        let is_shown = |app: &App| app.settings.workspace.is_visible(Panel::English);
        send(&mut app, [Message::Shortcut(main, Action::ClosePanel)]);
        assert!(is_shown(&app));
        send(&mut app, [Message::AskToQuit]);
        send(&mut app, [Message::Shortcut(floating, Action::ClosePanel)]);
        assert!(is_shown(&app) && app.quit_asked);
        send(&mut app, [Message::CancelQuit]);
        // Minimizing changes nothing in the app, and asks only for the window it is for.
        for window in [main, floating] {
            assert_eq!(app.shortcut(window, Action::Minimize).units(), 1);
        }
        send(&mut app, [Message::AskToQuit]);
        assert_eq!(app.shortcut(main, Action::Minimize).units(), 0);
        send(&mut app, [Message::CancelQuit]);
        send(&mut app, [Message::Shortcut(floating, Action::ClosePanel)]);
        assert!(!is_shown(&app) && app.floating.is_empty());
        // It comes back where it was.
        send(&mut app, [Message::Toggle(Panel::English)]);
        assert!(app.settings.workspace.is_floating(Panel::English));
        assert!(!app.quit_asked);
    }

    #[tokio::test]
    async fn arrow_keys_choose_a_match_only_in_match_setup() {
        use crate::app::match_list::Day;
        use crate::domain::matches::tests::game;
        let mut app = app();
        let (up, down) = (Action::PreviousMatch, Action::NextMatch);
        let step = |app: &mut App, action| {
            let main = app.main;
            send(app, [Message::Shortcut(main, action)]);
            let choice = app.matches.choice.as_ref();
            choice.and_then(|choice| Some(choice.game.as_ref()?.id.clone()))
        };
        assert_eq!(step(&mut app, down), None);
        // Opening Match setup asks for a list only once a day, and would empty this one.
        drop(app.matches.open(Timestamp::now()));
        let day = |matches| Day {
            matches,
            is_tomorrow: false,
            is_partial: false,
        };
        app.matches.day = Some(day(Vec::new()));
        assert_eq!((step(&mut app, down), step(&mut app, up)), (None, None));
        let clubs = ["arsenal", "everton"];
        let matches = ["a", "b", "c"].map(|id| game(id, Competition::FaCup, clubs, 0));
        app.matches.day = Some(day(matches.into()));
        let id = |id: &str| Some(id.to_owned());
        assert!(app.matches.choice.is_none());
        for (action, expected) in [
            (up, None),
            (down, id("a")),
            (up, None),
            (up, None),
            (down, id("a")),
            (down, id("b")),
            (down, id("c")),
            (down, id("c")),
        ] {
            assert_eq!(step(&mut app, action), expected);
        }
        // Two clubs that are not in the list.
        let others = ["chelsea", "fulham"].map(|id| crate::domain::clubs::by_id(id).unwrap());
        let choose = || [0, 1].map(|side| Message::ChooseClub(side, others[side]));
        let shown = app.matches.day.replace(day(Vec::new()));
        send(&mut app, choose());
        assert!(app.matches.choice.is_some());
        step(&mut app, up);
        assert!(app.matches.choice.is_none(), "**No match** is the only row");
        app.matches.day = shown;
        send(&mut app, choose());
        assert_eq!(step(&mut app, up), id("c"));
        // Not behind a dialog, a help message or the question, and not on another screen.
        let help = Popup::Help(Topic::InfoDelay, Rectangle::default());
        for (open, close) in [
            (Message::Open(Dialog::More), Message::CloseDialog),
            (Message::Open(Dialog::Settings), Message::CloseDialog),
            (Message::Popup(help), Message::ClosePopup),
            (Message::AskToQuit, Message::CancelQuit),
            (Message::CloseDialog, Message::Open(Dialog::Setup)),
        ] {
            send(&mut app, [open]);
            assert_eq!(step(&mut app, up), id("c"));
            send(&mut app, [close]);
        }
        send(&mut app, [Message::StartOrStop]);
        assert_eq!(step(&mut app, up), id("c"));
        reach(&mut app, State::Ended(Outcome::Stopped));
        // The captions show, not Match setup.
        assert_eq!(step(&mut app, up), id("c"));
        send(&mut app, [Message::Open(Dialog::Setup)]);
        assert_eq!(step(&mut app, up), id("b"));
    }

    /// Reports each offset back as Iced does, until the scroll ends.
    fn glide(app: &mut App, panel: Panel) -> Vec<f32> {
        let mut offsets = Vec::new();
        let mut now = Instant::now();
        while let Some(glide) = &app.glides[panel as usize] {
            let y = glide.clone().step(now).0;
            let end = app.reading[panel as usize].end;
            send(app, [Message::Frame(now)]);
            send(app, [Message::Scrolled(panel, y, end - y)]);
            offsets.push(y);
            now += Duration::from_millis(16);
            assert!(offsets.len() < 20, "never ends");
        }
        offsets
    }

    #[test]
    fn a_new_caption_glides_in_and_following_goes_on() {
        let mut app = app();
        let english = Panel::English;
        send(&mut app, [Message::Scrolled(english, 300.0, 0.0)]);
        assert!(app.glides.iter().all(Option::is_none));
        send(&mut app, [Message::Scrolled(english, 300.0, 40.0)]);
        // Another caption arrives before and during the scroll.
        send(&mut app, [Message::Scrolled(english, 300.0, 60.0)]);
        let half = Instant::now() + Duration::from_millis(50);
        send(&mut app, [Message::Frame(half)]);
        let at = app.glides[0].as_ref().unwrap().last();
        assert!(at > 300.0 && at < 360.0);
        send(&mut app, [Message::Scrolled(english, at, 400.0 - at)]);
        let offsets = glide(&mut app, english);
        assert!(offsets.is_sorted() && offsets[0] >= at);
        assert_eq!(offsets.last(), Some(&400.0));
        assert!(app.reading[0].following);
        // With no scroll left, nothing asks for frames.
        assert!(app.glides.iter().all(Option::is_none));
    }

    #[test]
    fn the_viewer_ends_a_scroll() {
        let mut app = app();
        let english = Panel::English;
        let grow = |app: &mut App| {
            send(app, [Message::Scrolled(english, 300.0, 0.0)]);
            send(app, [Message::Scrolled(english, 300.0, 90.0)]);
            let half = Instant::now() + Duration::from_millis(50);
            send(app, [Message::Frame(half)]);
        };
        grow(&mut app);
        // Up from where the scroll was, but still below where it began.
        let up = app.glides[0].as_ref().unwrap().last() - 10.0;
        assert!(up > 300.0);
        send(&mut app, [Message::Scrolled(english, up, 390.0 - up)]);
        assert!(app.glides[0].is_none() && !app.reading[0].following);
        assert_eq!(app.reading[0].offset, up);
        // Scrolling down goes on to the end.
        grow(&mut app);
        let down = app.glides[0].as_ref().unwrap().last() + 5.0;
        send(&mut app, [Message::Scrolled(english, down, 390.0 - down)]);
        assert!(app.reading[0].following);
        assert_eq!(glide(&mut app, english).last(), Some(&390.0));
    }

    #[test]
    fn a_scroll_to_an_earlier_caption_is_not_the_viewers() {
        let mut app = app();
        let korean = Panel::Korean;
        send(&mut app, [Message::Scrolled(korean, 900.0, 0.0)]);
        send(&mut app, [Message::Centered(korean, 200.0, 900.0)]);
        assert!(!app.reading[2].following);
        // A new caption does not pull the panel back.
        send(&mut app, [Message::Scrolled(korean, 900.0, 40.0)]);
        assert_eq!(glide(&mut app, korean).last(), Some(&200.0));
        assert!(!app.reading[2].following);
        send(&mut app, [Message::Latest(korean)]);
        assert_eq!(glide(&mut app, korean).last(), Some(&940.0));
        assert!(app.reading[2].following);
    }

    #[test]
    fn a_panel_moved_during_a_scroll_goes_straight_to_its_place() {
        let mut app = app();
        let english = Panel::English;
        send(&mut app, [Message::Scrolled(english, 900.0, 0.0)]);
        send(&mut app, [Message::Centered(english, 200.0, 900.0)]);
        send(&mut app, [Message::Float(english)]);
        assert!(app.glides.iter().all(Option::is_none));
        assert_eq!((app.reading[0].offset, app.settling), (200.0, true));
        // Offsets from placing the panel are not the viewer's.
        send(&mut app, [Message::Scrolled(english, 0.0, 900.0)]);
        assert!(app.glides[0].is_none() && !app.reading[0].following);
        assert_eq!(app.reading[0].offset, 200.0);
    }

    #[test]
    fn reduce_motion_is_read_at_each_scroll() {
        thread_local!(static REDUCED: Cell<bool> = const { Cell::new(false) });
        let mut app = app();
        app.is_motion_reduced = || REDUCED.get();
        let english = Panel::English;
        for reduced in [false, true, false] {
            REDUCED.set(reduced);
            send(&mut app, [Message::Scrolled(english, 300.0, 0.0)]);
            for scroll in [
                Message::Scrolled(english, 300.0, 40.0),
                Message::Centered(english, 100.0, 340.0),
                Message::Latest(english),
            ] {
                app.glides[0] = None;
                send(&mut app, [scroll]);
                assert_eq!(app.glides[0].is_none(), reduced);
            }
            assert!(app.reading[0].following);
            app.glides[0] = None;
        }
    }

    #[test]
    fn new_problems_do_not_move_the_list_being_read() {
        let mut app = app();
        let mut at = 0;
        let mut add = |app: &mut App, count: u64| {
            for _ in 0..count {
                at += 1;
                let gap = Problem::AudioGap(Duration::from_secs(at));
                let other = Problem::NameChecksBehind;
                let problem = if at % 2 == 0 { gap } else { other };
                app.status.problems.record(Duration::ZERO, at, problem);
            }
        };
        send(&mut app, [Message::Show(Screen::Status)]);
        send(&mut app, [Message::ShowStatus(StatusPage::Problems)]);
        add(&mut app, 10);
        // At the top, the newest stays visible.
        assert_eq!(app.place_problems().units(), 0);
        send(&mut app, [Message::ProblemsScrolled(50.0)]);
        assert_eq!(app.problem_scroll.anchor, Some((9, None)));
        send(&mut app, [Message::ProblemPlaced(9, 30.0)]);
        assert_eq!(app.problem_scroll.offset, 50.0);
        // Two lines arrive one after the other, and both answers come late.
        add(&mut app, 2);
        assert_eq!(app.place_problems().units(), 1);
        send(&mut app, [Message::ProblemPlaced(9, 60.0)]);
        send(&mut app, [Message::ProblemPlaced(9, 90.0)]);
        assert_eq!(app.problem_scroll.offset, 110.0);
        // The newest line repeats, and wraps because of its count.
        send(&mut app, [Message::ProblemPlaced(9, 110.0)]);
        assert_eq!(app.problem_scroll.offset, 130.0);
        // With a full list, each new line still counts, until the line is gone.
        add(&mut app, 190);
        assert_eq!(app.status.problems.list.len(), 200);
        send(&mut app, [Message::ProblemPlaced(9, 5_000.0)]);
        assert_eq!(app.problem_scroll.offset, 5_020.0);
        send(&mut app, [Message::ProblemsScrolled(4_000.0)]);
        assert_eq!(app.problem_scroll.anchor, Some((9, Some(5_000.0))));
        add(&mut app, 10);
        send(&mut app, [Message::ProblemsScrolled(4_000.0)]);
        assert_eq!(app.problem_scroll.anchor, Some((211, None)));
        send(&mut app, [Message::ProblemsScrolled(0.0)]);
        assert_eq!(app.problem_scroll.anchor, None);
        send(&mut app, [Message::ProblemsScrolled(70.0)]);
        send(&mut app, [Message::ClearProblems]);
        assert_eq!(app.problem_scroll.anchor, None);
        assert_eq!(app.problem_scroll.offset, 0.0);
    }

    #[test]
    fn auto_correction_is_edited_over_match_setup() {
        let mut app = app();
        let open = |app: &mut App| {
            let dialogs = [Dialog::Setup, Dialog::Advanced, Dialog::Corrections];
            send(app, dialogs.map(Message::Open));
        };
        send(&mut app, [Message::Open(Dialog::Advanced)]);
        assert_eq!(app.dialog(), Some(Dialog::Setup), "there is no team yet");
        send(&mut app, [sheet()]);
        open(&mut app);
        assert_eq!(app.editing.teams, ["Arsenal", "Wrexham"]);
        let typed = |list, [heard, written]: [&str; 2]| {
            let typed = |side, text: &str| Message::CorrectionTyped(list, side, Typed(text.into()));
            [typed(0, heard), typed(1, written)]
        };
        send(&mut app, typed(List::English, ["Sacker", "Saka"]));
        send(&mut app, [Message::AddCorrection(List::English)]);
        assert_eq!(app.corrections.of("Arsenal").english.len(), 1);
        assert_eq!(app.editing.drafts[0], <[Typed; 2]>::default());
        // A refused entry stays, and keeps the editor open.
        send(&mut app, typed(List::Korean, ["Saka", "Saka!"]));
        send(&mut app, [Message::FinishCorrections]);
        assert_eq!(app.dialog(), Some(Dialog::Corrections));
        assert!(app.editing.refusal.is_some());
        send(&mut app, [Message::CorrectionTeam(1)]);
        assert_eq!(app.editing.side, 0);
        // **Done** and another team add what was typed on both sides, and Esc drops it.
        send(&mut app, typed(List::Korean, ["Saka", "사카"]));
        send(&mut app, [Message::CorrectionTeam(1)]);
        assert_eq!(app.corrections.of("Arsenal").korean.len(), 1);
        send(&mut app, typed(List::English, ["Sacker", "Sako"]));
        send(&mut app, [Message::FinishCorrections]);
        assert_eq!(app.dialog(), Some(Dialog::Advanced));
        assert_eq!(app.corrections.of("Wrexham").english.len(), 1);
        open(&mut app);
        send(&mut app, typed(List::English, ["Burn", "Byrne"]));
        for expected in [Some(Dialog::Advanced), Some(Dialog::Setup), None] {
            press(
                &mut app,
                Key::Named(keyboard::key::Named::Escape),
                Default::default(),
            );
            assert_eq!(app.dialog(), expected);
        }
        assert_eq!(app.corrections.of("Arsenal").english.len(), 1);
        open(&mut app);
        send(&mut app, [Message::DeleteCorrection(List::Korean, 0)]);
        assert!(app.corrections.of("Arsenal").korean.is_empty());

        // New squads leave the entries alone.
        let before = app.corrections.of("Arsenal");
        send(&mut app, [Message::RefreshSquads]);
        assert_eq!(app.corrections.of("Arsenal"), before);

        // A click on **Done** ends a syllable that the input method was still building.
        send(&mut app, typed(List::Korean, ["Leeds", "리즈"]));
        let composing = |syllable: &str| Message::Composing(Some(Typed(syllable.into())));
        let in_korean = || Message::ComposingIn(corrections::field_id(List::Korean, 1));
        send(
            &mut app,
            [
                composing("티"),
                in_korean(),
                composing("팀"),
                Message::Composing(None),
            ],
        );
        send(&mut app, [Message::FinishCorrections]);
        assert_eq!(app.corrections.of("Arsenal").korean[0].written, "리즈팀");
        open(&mut app);
        send(&mut app, [Message::DeleteCorrection(List::Korean, 0)]);
        // The same if the field closes after the click, and a syllable that was typed counts once.
        send(&mut app, typed(List::Korean, ["Leeds", "리즈"]));
        send(
            &mut app,
            [
                composing("팀"),
                in_korean(),
                Message::AddCorrection(List::Korean),
            ],
        );
        send(&mut app, [Message::Composing(None)]);
        assert_eq!(app.corrections.of("Arsenal").korean[0].written, "리즈팀");
        assert_eq!(app.editing.drafts[1], <[Typed; 2]>::default());
        send(&mut app, [composing("팀"), in_korean(), composing("")]);
        send(&mut app, typed(List::Korean, ["Leeds", "팀"]));
        send(&mut app, [Message::Composing(None)]);
        assert_eq!(app.editing.drafts[1][1].0, "팀");

        // Start closes all three, and nothing opens them during a session.
        send(&mut app, [Message::StartOrStop]);
        assert_eq!(app.dialog(), None);
        open(&mut app);
        assert_eq!(app.dialog(), None);
        // Name checking is off, so only the entries are used.
        let session = app.session.as_ref().unwrap();
        assert!(!session.checks_names && session.snapshot.checks.is_some());
        reach(&mut app, State::Ended(Outcome::Stopped));
        send(&mut app, [Message::NoMatch, Message::StartOrStop]);
        let session = app.session.as_ref().unwrap();
        assert!(session.snapshot.checks.is_none());
    }

    /// A match sheet with two players in each team, and Quick Edit open.
    fn quick_edit() -> App {
        use crate::domain::roster::tests::{person, roster};
        let mut app = app();
        let home = vec![
            person("Bukayo Saka", "ENG", "부카요 사카"),
            person("Dan Burn", "ENG", ""),
        ];
        let away = vec![
            person("Tom Burn", "ENG", ""),
            person("Wu Lei", "CHN", "우 레이"),
        ];
        let clubs = [roster("Arsenal", home), roster("Wrexham", away)];
        let sheet = Message::Sheet(Box::new(None), PathBuf::from("sheet.yaml"), Ok(clubs));
        let dialogs = [
            Dialog::Setup,
            Dialog::Advanced,
            Dialog::Corrections,
            Dialog::Quick,
        ];
        send(&mut app, [sheet]);
        send(&mut app, dialogs.map(Message::Open));
        assert_eq!(app.dialog(), Some(Dialog::Quick));
        app
    }

    /// Types into the cell of the row that shows `name`, or of the last row without one.
    fn type_into(app: &mut App, name: &str, side: usize, text: &str) {
        let key = app.quick.key_of(name);
        send(app, [Message::QuickTyped(key, side, Typed(text.into()))]);
    }

    fn pairs(app: &App, team: &str, list: List) -> Vec<String> {
        let entries = app.corrections.of(team);
        let entries = entries.list(list).iter();
        entries
            .map(|entry| format!("{} > {}", entry.heard, entry.written))
            .collect()
    }

    #[test]
    fn a_filled_cell_is_saved_after_a_pause() {
        use List::{English, Korean};
        let mut app = quick_edit();
        type_into(&mut app, "Saka", 0, "Sack");
        let early = app.quick.pauses();
        type_into(&mut app, "Saka", 0, "Sacker");
        send(&mut app, [Message::QuickPaused(early)]);
        assert!(pairs(&app, "Arsenal", English).is_empty(), "still typing");
        let pause = |app: &mut App| {
            let newest = app.quick.pauses();
            send(app, [Message::QuickPaused(newest)]);
        };
        pause(&mut app);
        assert_eq!(pairs(&app, "Arsenal", English), ["Sacker > Saka"]);
        // It changes in place. An empty cell deletes it.
        type_into(&mut app, "Saka", 0, "Saker");
        pause(&mut app);
        assert_eq!(pairs(&app, "Arsenal", English), ["Saker > Saka"]);
        type_into(&mut app, "Saka", 0, " ");
        pause(&mut app);
        assert!(pairs(&app, "Arsenal", English).is_empty());

        send(&mut app, [Message::QuickShow(0, Some(Korean))]);
        type_into(&mut app, "사카", 1, "싸카");
        pause(&mut app);
        assert_eq!(pairs(&app, "Arsenal", Korean), ["Saka > 싸카"]);
        // The last good one stays while a cell is refused.
        type_into(&mut app, "사카", 1, "싸ㅋ");
        pause(&mut app);
        assert_eq!(pairs(&app, "Arsenal", Korean), ["Saka > 싸카"]);
        type_into(&mut app, "사카", 1, "싸카");

        // An added row is saved once both sides are filled. A Korean name is saved as its
        // English one, and another Korean word as it is.
        for (before, after) in [("부카요 사카", "부카요 싸카"), ("감독", "코치")] {
            send(&mut app, [Message::QuickAdd]);
            type_into(&mut app, "", 0, before);
            pause(&mut app);
            type_into(&mut app, "", 1, after);
            pause(&mut app);
        }
        let all = ["Saka > 싸카", "Bukayo Saka > 부카요 싸카", "감독 > 코치"];
        assert_eq!(pairs(&app, "Arsenal", Korean), all);
        assert!(!app.quick.is_changed());
    }

    #[test]
    fn every_way_out_of_quick_edit_saves() {
        let ways: [(Vec<Message>, Option<Dialog>); 7] = [
            (vec![Message::CloseDialog], Some(Dialog::Corrections)),
            (vec![Message::QuickShow(1, None)], Some(Dialog::Quick)),
            (
                vec![Message::QuickShow(0, Some(List::Korean))],
                Some(Dialog::Quick),
            ),
            (vec![Message::Show(Screen::Status)], None),
            (vec![Message::StartOrStop], None),
            (vec![Message::AskToQuit], Some(Dialog::Quick)),
            (vec![Message::QuickNext(0, 0)], Some(Dialog::Quick)),
        ];
        for (way, dialog) in ways {
            let mut app = quick_edit();
            type_into(&mut app, "Saka", 0, "Sacker");
            assert!(app.quick.is_changed());
            let name = format!("{way:?}");
            send(&mut app, way);
            assert_eq!(
                pairs(&app, "Arsenal", List::English),
                ["Sacker > Saka"],
                "{name}"
            );
            assert_eq!(app.dialog(), dialog, "{name}");
            if let Some(session) = &app.session {
                assert!(session.snapshot.checks.is_some(), "the session uses it");
            }
        }
    }

    #[test]
    fn a_refused_cell_holds_the_dialogs_once() {
        let mut app = quick_edit();
        type_into(&mut app, "Saka", 0, "Saka");
        send(&mut app, [Message::CloseDialog]);
        assert_eq!(app.dialog(), Some(Dialog::Quick));
        send(&mut app, [Message::CloseDialog]);
        assert_eq!(app.dialog(), Some(Dialog::Corrections));
        assert!(pairs(&app, "Arsenal", List::English).is_empty());
        // A pair that is refused in the editor keeps Quick Edit closed.
        let typed =
            |side, text: &str| Message::CorrectionTyped(List::Korean, side, Typed(text.into()));
        send(
            &mut app,
            [
                typed(0, "Saka"),
                typed(1, "Saka!"),
                Message::Open(Dialog::Quick),
            ],
        );
        assert_eq!(app.dialog(), Some(Dialog::Corrections));
        send(&mut app, [typed(1, "싸카"), Message::Open(Dialog::Quick)]);
        assert_eq!(app.dialog(), Some(Dialog::Quick));
        assert_eq!(pairs(&app, "Arsenal", List::Korean), ["Saka > 싸카"]);
        // A half-filled row is not refused, only dropped.
        send(&mut app, [Message::QuickAdd]);
        type_into(&mut app, "", 0, "Sacker");
        send(&mut app, [Message::CloseDialog]);
        assert_eq!(app.dialog(), Some(Dialog::Corrections));
        assert!(pairs(&app, "Arsenal", List::English).is_empty());
    }

    #[test]
    fn an_unfinished_syllable_goes_to_its_own_cell() {
        let mut app = quick_edit();
        send(&mut app, [Message::QuickShow(0, Some(List::Korean))]);
        type_into(&mut app, "사카", 1, "싸");
        let syllable = || Message::Composing(Some(Typed("카".into())));
        let field = app.quick.cell("사카", 1);
        send(
            &mut app,
            [syllable(), Message::ComposingIn(field), Message::Pressed],
        );
        send(&mut app, [Message::CloseDialog]);
        assert_eq!(pairs(&app, "Arsenal", List::Korean), ["Saka > 싸카"]);
        // A pause saves what the cell shows, and the syllable stays open.
        send(&mut app, [Message::Open(Dialog::Quick)]);
        send(&mut app, [Message::QuickShow(0, Some(List::Korean))]);
        type_into(&mut app, "사카", 1, "싸");
        let field = app.quick.cell("사카", 1);
        send(&mut app, [syllable(), Message::ComposingIn(field)]);
        let newest = app.quick.pauses();
        send(&mut app, [Message::QuickPaused(newest)]);
        assert_eq!(pairs(&app, "Arsenal", List::Korean), ["Saka > 싸카"]);
        assert_eq!(app.editing.composing.0, "카");
        type_into(&mut app, "사카", 1, "싸카");
        send(&mut app, [Message::Composing(Some(Typed::default()))]);
        send(&mut app, [Message::CloseDialog]);
        assert_eq!(pairs(&app, "Arsenal", List::Korean), ["Saka > 싸카"]);
        // In a name that can only be read, no field is found.
        send(
            &mut app,
            [Message::Open(Dialog::Quick), syllable(), Message::Pressed],
        );
        send(&mut app, [syllable(), Message::CloseDialog]);
        assert_eq!(pairs(&app, "Arsenal", List::Korean), ["Saka > 싸카"]);
        assert_eq!(app.editing.drafts, <[[Typed; 2]; 2]>::default());
    }

    #[test]
    fn names_can_be_missing_shared_or_late() {
        let mut app = quick_edit();
        let squads = std::mem::take(&mut app.rosters.squads);
        send(&mut app, [Message::QuickShow(0, Some(List::Korean))]);
        send(&mut app, [Message::QuickAdd]);
        assert_eq!(app.quick.names(), [""], "only the added row");
        type_into(&mut app, "", 0, "감독");
        app.rosters.squads = squads;
        app.refresh_quick();
        // Both teams have a Burn, so the row stays and the dialog tells about the other one.
        let names = ["Burn", "Dan Burn", "사카", "부카요 사카", "감독"];
        assert_eq!(app.quick.names(), names);
        // Words in Korean that are nobody's name stay as they are.
        assert_eq!(app.saved_words(List::Korean, "감독"), "감독");
        assert_eq!(
            app.saved_words(List::Korean, " 부카요  사카 "),
            "Bukayo Saka"
        );
    }

    #[tokio::test]
    async fn squads_that_load_late_do_not_lose_what_was_just_typed() {
        use crate::domain::matches::{Competition, tests::game};
        let mut app = app_with(Arc::new(Stub::default()));
        let now = Timestamp::now();
        let clubs = ["arsenal", "everton"];
        let game = game("1", Competition::PremierLeague, clubs, now.as_second());
        let choice = Choice::from_game(&game);
        app.matches.choose(Some(choice.clone()));
        let squads = app.rosters.follow(Some(&choice), now).unwrap();
        let saved = app
            .corrections
            .add("Arsenal", List::Korean, "Arsenal 0", "영");
        assert!(saved.is_ok());
        let dialogs = [
            Dialog::Setup,
            Dialog::Advanced,
            Dialog::Corrections,
            Dialog::Quick,
        ];
        send(&mut app, dialogs.map(Message::Open));
        send(&mut app, [Message::QuickShow(0, Some(List::Korean))]);
        type_into(&mut app, "", 1, "공");
        send(&mut app, [Message::Squads(squads.await)]);
        assert_eq!(pairs(&app, "Arsenal", List::Korean), ["Arsenal 0 > 공"]);
    }

    #[test]
    fn a_damaged_file_leaves_quick_edit_to_read() {
        let mut app = quick_edit();
        app.corrections.trouble = Some(crate::app::corrections::Trouble::Unreadable);
        type_into(&mut app, "Saka", 0, "Sacker");
        send(&mut app, [Message::CloseDialog]);
        assert_eq!(app.dialog(), Some(Dialog::Corrections));
        assert!(pairs(&app, "Arsenal", List::English).is_empty());
    }
}
