//! The viewer's choices that last between launches.

use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};
use std::path::PathBuf;
use std::sync::{Arc, Mutex, PoisonError};

use serde::{Deserialize, Serialize};

use crate::domain::clubs::{CLUBS, Side};
use crate::domain::session::AudioSource;

/// The model that P1-M39 measured.
pub const MODEL: &str = "cohere-transcribe-2.0-bf16";
/// The model that P1-M45 measured.
pub const NAME_MODEL: &str = "Qwen4-35B-A3B-oQ6e-mtp";
/// The model that P1-M20 chose.
pub const TRANSLATION_MODEL: &str = "Hy-MT3-7B-MLX-8bit";
pub const CONTEXT_CAPTIONS: [usize; 4] = [0, 1, 2, 3];
pub const TEMPERATURES: [f64; 3] = [0.0, 0.3, 0.7];
pub const TOP_PS: [f64; 3] = [0.6, 0.8, 1.0];
/// Zero turns it off.
pub const TOP_KS: [u32; 3] = [20, 40, 0];
pub const REPETITION_PENALTIES: [f64; 3] = [1.0, 1.05, 1.1];
pub const MOST_TOKENS: [u32; 3] = [100, 200, 400];
pub const WINDOW_SECONDS: [u32; 2] = [6, 12];
pub const INTERVAL_SECONDS: [u32; 2] = [1, 2];
/// Seconds that Info stays behind its source.
pub const INFO_DELAYS: [u32; 7] = [0, 15, 30, 45, 60, 90, 120];
pub const CAPTION_SIZES: std::ops::RangeInclusive<u32> = 14..=36;
/// Seconds of audio before the caption panels clear.
pub const CLEAR_SECONDS: [u32; 6] = [30, 60, 90, 120, 180, 300];

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Settings {
    pub ask_before_quitting: bool,
    pub appearance: Appearance,
    pub audio_source: AudioSource,
    /// Whether sessions are recorded.
    pub record: bool,
    /// The names of the two clubs used last.
    pub last_match: Option<[String; 2]>,
    /// Where the match sheet used last is, if the clubs came from one.
    pub last_sheet: Option<PathBuf>,
    pub match_info: bool,
    pub info_delay: u32,
    pub info_tab: InfoTab,
    pub info_item: InfoItem,
    pub caption_size: u32,
    pub show_times: bool,
    pub caption_style: CaptionStyle,
    pub name_colors: NameColors,
    pub clear_captions: bool,
    pub clear_seconds: u32,
    pub transcription: Transcription,
    pub name_checking: NameChecking,
    pub korean_translation: KoreanMode,
    pub translation: Translation,
    pub omlx: Address,
    pub workspace: Workspace,
    pub windows: Windows,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            ask_before_quitting: true,
            appearance: Appearance::MatchMacos,
            audio_source: AudioSource::SystemAudio,
            record: false,
            last_match: None,
            last_sheet: None,
            match_info: false,
            info_delay: 60,
            info_tab: InfoTab::MatchData,
            info_item: InfoItem::Lineups,
            caption_size: 18,
            show_times: true,
            caption_style: CaptionStyle::Traditional,
            name_colors: NameColors::HomeAndAway,
            clear_captions: true,
            clear_seconds: 120,
            transcription: Transcription::default(),
            name_checking: NameChecking::default(),
            korean_translation: KoreanMode::Off,
            translation: Translation::default(),
            omlx: Address::default(),
            workspace: Workspace::default(),
            windows: Windows::default(),
        }
    }
}

impl Settings {
    /// Whether every value is one the viewer could have chosen. The file can be edited by hand.
    pub fn is_valid(&self) -> bool {
        CAPTION_SIZES.contains(&self.caption_size)
            && self.caption_size.is_multiple_of(2)
            && INFO_DELAYS.contains(&self.info_delay)
            && CLEAR_SECONDS.contains(&self.clear_seconds)
            && WINDOW_SECONDS.contains(&self.transcription.window_seconds)
            && INTERVAL_SECONDS.contains(&self.transcription.interval_seconds)
            && !self.transcription.model.is_empty()
            && !self.name_checking.model.is_empty()
            && self.translation.is_valid()
            && self.omlx.port != 0
            && self.workspace.is_valid()
    }

    /// Seconds of audio before the caption panels clear, if they do.
    pub fn clear_every(&self) -> Option<u32> {
        self.clear_captions.then_some(self.clear_seconds)
    }

    pub fn last_clubs(&self) -> Option<(Side, Side)> {
        let side = |name: &String| {
            let club = CLUBS.iter().find(|club| club.name == name);
            club.map_or_else(|| Side::Other(name.clone()), Side::Club)
        };
        self.last_match
            .as_ref()
            .map(|[home, away]| (side(home), side(away)))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Appearance {
    MatchMacos,
    Light,
    Dark,
}

/// How the caption panels draw their text.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CaptionStyle {
    /// Only confirmed words, and no gray text.
    Simple,
    Traditional,
    /// Names, big moments and times in color.
    Vivid,
}

/// The colors of names in Vivid.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NameColors {
    HomeAndAway,
    Club,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum InfoTab {
    MatchData,
    LiveText,
}

/// The items of the Info sidebar.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum InfoItem {
    Lineups,
    Events,
    Statistics,
    Table,
    Form,
    MatchDetails,
}

/// How speech is recognized. Fixed at Start.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Transcription {
    pub model: String,
    /// Seconds of audio in each request.
    pub window_seconds: u32,
    /// Seconds between requests.
    pub interval_seconds: u32,
}

impl Default for Transcription {
    fn default() -> Self {
        Self {
            model: MODEL.into(),
            window_seconds: 12,
            interval_seconds: 1,
        }
    }
}

/// The names in captions are checked only when a match is chosen too.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NameChecking {
    pub is_on: bool,
    pub model: String,
}

impl Default for NameChecking {
    fn default() -> Self {
        Self {
            is_on: false,
            model: NAME_MODEL.into(),
        }
    }
}

/// Which English text is translated. After correction needs name checking.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum KoreanMode {
    Off,
    FromTranscription,
    AfterCorrection,
}

/// How the translation model is asked. Fixed at Start.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Translation {
    /// How many earlier captions go with each one.
    pub context_captions: usize,
    pub temperature: f64,
    pub top_p: f64,
    pub top_k: u32,
    pub repetition_penalty: f64,
    pub max_tokens: u32,
}

impl Default for Translation {
    fn default() -> Self {
        Self {
            context_captions: 3,
            temperature: 0.0,
            top_p: 0.6,
            top_k: 20,
            repetition_penalty: 1.05,
            max_tokens: 200,
        }
    }
}

impl Translation {
    fn is_valid(&self) -> bool {
        CONTEXT_CAPTIONS.contains(&self.context_captions)
            && TEMPERATURES.contains(&self.temperature)
            && TOP_PS.contains(&self.top_p)
            && TOP_KS.contains(&self.top_k)
            && REPETITION_PENALTIES.contains(&self.repetition_penalty)
            && MOST_TOKENS.contains(&self.max_tokens)
    }
}

/// Where oMLX listens. The key and captions go there, so it can only be this Mac.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Address {
    pub host: Host,
    pub port: u16,
}

impl Default for Address {
    fn default() -> Self {
        Self {
            host: Host::V4,
            port: 8196,
        }
    }
}

impl Address {
    pub fn socket(self) -> SocketAddr {
        let ip: IpAddr = match self.host {
            Host::V4 => Ipv4Addr::LOCALHOST.into(),
            Host::V6 => Ipv6Addr::LOCALHOST.into(),
        };
        (ip, self.port).into()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Host {
    #[serde(rename = "127.0.0.1")]
    V4,
    #[serde(rename = "::1")]
    V6,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Layout {
    Single,
    Columns2,
    Columns3,
    Rows2,
    Rows3,
    TwoByTwo,
}

impl Layout {
    pub fn columns(self) -> usize {
        match self {
            Self::Single | Self::Rows2 | Self::Rows3 => 1,
            Self::Columns2 | Self::TwoByTwo => 2,
            Self::Columns3 => 3,
        }
    }

    pub fn rows(self) -> usize {
        match self {
            Self::Single | Self::Columns2 | Self::Columns3 => 1,
            Self::Rows2 | Self::TwoByTwo => 2,
            Self::Rows3 => 3,
        }
    }

    pub fn cells(self) -> usize {
        self.columns() * self.rows()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Place {
    Docked(usize),
    Floating,
    Hidden { was_floating: bool },
}

/// Where each panel is, in the order English, Corrected English, Korean and Info.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Workspace {
    pub layout: Layout,
    pub places: [Place; 4],
    pub last_cells: [Option<usize>; 4],
}

impl Default for Workspace {
    fn default() -> Self {
        let hidden = Place::Hidden {
            was_floating: false,
        };
        Self {
            layout: Layout::Single,
            places: [Place::Docked(0), hidden, hidden, hidden],
            last_cells: [Some(0), None, None, None],
        }
    }
}

impl Workspace {
    /// Whether every docked panel has a cell of its own.
    fn is_valid(&self) -> bool {
        let mut taken = [false; 4];
        self.places.iter().all(|place| match place {
            Place::Docked(cell) => {
                *cell < self.layout.cells() && !std::mem::replace(&mut taken[*cell], true)
            }
            _ => true,
        })
    }
}

/// The last place of each window. A missing value means the first-launch one.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Windows {
    pub main: Frame,
    /// In the same order as [`Workspace::places`].
    pub panels: [Frame; 4],
    /// The sizes of the two large dialogs.
    pub match_setup: Option<(f32, f32)>,
    pub settings: Option<(f32, f32)>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
pub struct Frame {
    pub position: Option<(f32, f32)>,
    pub size: Option<(f32, f32)>,
}

pub trait SettingsStore: Send + Sync {
    /// The saved settings, or the first-launch ones if they are missing or unreadable.
    fn load(&self) -> Settings;

    fn save(&self, settings: &Settings) -> std::io::Result<()>;
}

/// Saves the newest settings, one write at a time.
pub struct Saver {
    store: Arc<dyn SettingsStore>,
    waiting: Mutex<Option<Settings>>,
    writing: Mutex<()>,
}

impl Saver {
    pub fn new(store: Arc<dyn SettingsStore>) -> Self {
        Self {
            store,
            waiting: Mutex::default(),
            writing: Mutex::default(),
        }
    }

    pub fn load(&self) -> Settings {
        self.store.load()
    }

    /// Sets what the next `flush` writes, without any file access. Returns whether nothing was
    /// waiting, so the caller must arrange a `flush`.
    pub fn set(&self, settings: Settings) -> bool {
        let mut waiting = self.waiting.lock().unwrap_or_else(PoisonError::into_inner);
        waiting.replace(settings).is_none()
    }

    /// Writes what is waiting. If it fails, the choices still hold for this run.
    pub fn flush(&self) {
        let _writing = self.writing.lock().unwrap_or_else(PoisonError::into_inner);
        let waiting = self
            .waiting
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take();
        // Logged without its text, which can hold a path.
        if let Some(settings) = waiting
            && let Err(error) = self.store.save(&settings)
        {
            tracing::error!(kind = ?error.kind(), "settings not saved");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Default)]
    struct Saved(Mutex<Vec<u32>>);

    impl SettingsStore for Saved {
        fn load(&self) -> Settings {
            Settings::default()
        }

        fn save(&self, settings: &Settings) -> std::io::Result<()> {
            self.0.lock().unwrap().push(settings.caption_size);
            Ok(())
        }
    }

    #[test]
    fn only_the_newest_settings_are_written() {
        let saved = Arc::new(Saved::default());
        let saver = Saver::new(saved.clone());
        let sized = |caption_size| Settings {
            caption_size,
            ..Settings::default()
        };
        assert!(saver.set(sized(20)));
        assert!(!saver.set(sized(22)));
        saver.flush();
        saver.flush();
        assert!(saver.set(sized(24)));
        saver.flush();
        assert_eq!(*saved.0.lock().unwrap(), [22, 24]);
    }

    #[test]
    fn two_panels_cannot_share_a_cell() {
        let mut workspace = Workspace::default();
        assert!(workspace.is_valid());
        workspace.layout = Layout::Columns2;
        workspace.places[1] = Place::Docked(1);
        assert!(workspace.is_valid());
        workspace.places[2] = Place::Docked(1);
        assert!(!workspace.is_valid());
        workspace.places[2] = Place::Docked(2);
        assert!(!workspace.is_valid());
    }

    #[test]
    fn both_hosts_are_this_mac() {
        for (host, address) in [(Host::V4, "127.0.0.1:80"), (Host::V6, "[::1]:80")] {
            let socket = Address { host, port: 80 }.socket();
            assert!(socket.ip().is_loopback());
            assert_eq!(socket.to_string(), address);
        }
    }
}
