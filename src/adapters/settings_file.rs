//! Keeps the settings and the keys typed in the app in `~/Library/Application Support/Comment Smash/`.

use std::io::Write;
use std::os::unix::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};
use std::{env, fs, io};

use serde::Serialize;
use serde_json::Value;

use crate::app::connection::{Key, KeyStore};
use crate::app::settings::{KoreanMode, Settings, SettingsStore};

const SCHEMA_VERSION: u32 = 1;

pub fn in_app_folder(name: &str) -> Option<PathBuf> {
    let folder = env::home_dir()?.join("Library/Application Support/Comment Smash");
    Some(folder.join(name))
}

/// Writes a file that only this account can read.
pub fn write(path: Option<&Path>, text: &str) -> io::Result<()> {
    let path = path.ok_or(io::ErrorKind::NotFound)?;
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder)?;
    }
    let partial = path.with_extension("partial");
    // One left by a crash would keep its own permissions.
    match fs::remove_file(&partial) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => return Err(error),
        _ => {}
    }
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(&partial)?;
    file.write_all(text.as_bytes())?;
    // Renaming replaces the file in one step, so a crash never leaves half of one.
    fs::rename(partial, path)
}

/// `None` without a home folder, so nothing can be saved.
pub struct SettingsFile(Option<PathBuf>);

impl SettingsFile {
    pub fn new() -> Self {
        Self(in_app_folder("settings.yaml"))
    }
}

impl SettingsStore for SettingsFile {
    fn load(&self) -> Settings {
        let Some(path) = &self.0 else {
            return Settings::default();
        };
        let settings = match fs::read_to_string(path) {
            Ok(yaml) => parse(&yaml),
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Settings::default(),
            Err(_) => None,
        };
        settings.unwrap_or_else(|| {
            tracing::warn!("saved settings unreadable, using the first-launch ones");
            Settings::default()
        })
    }

    fn save(&self, settings: &Settings) -> io::Result<()> {
        write(self.0.as_deref(), &format(settings)?)
    }
}

#[derive(Serialize)]
struct File<'a> {
    schema_version: u32,
    #[serde(flatten)]
    settings: &'a Settings,
}

fn format(settings: &Settings) -> io::Result<String> {
    let file = File {
        schema_version: SCHEMA_VERSION,
        settings,
    };
    serde_saphyr::to_string(&file).map_err(io::Error::other)
}

/// Takes each saved value that is valid, and the first-launch one for the rest.
fn parse(yaml: &str) -> Option<Settings> {
    let saved: Value = serde_saphyr::from_str(yaml).ok()?;
    if saved["schema_version"] != SCHEMA_VERSION {
        return None;
    }
    let mut settings = Settings::default();
    let mut values = serde_json::to_value(&settings).ok()?;
    let mut paths = Vec::new();
    leaves(&values, String::new(), &mut paths);
    for path in paths {
        let (Some(new), Some(value)) = (saved.pointer(&path), values.pointer_mut(&path)) else {
            continue;
        };
        let old = std::mem::replace(value, new.clone());
        match serde_json::from_value::<Settings>(values.clone()) {
            Ok(changed) if changed.is_valid() => settings = changed,
            _ => {
                tracing::warn!(setting = path, "saved setting invalid, using the default");
                *values.pointer_mut(&path)? = old;
            }
        }
    }
    // Only a file edited by hand can say this.
    if !settings.name_checking.is_on && settings.korean_translation == KoreanMode::AfterCorrection {
        settings.korean_translation = KoreanMode::Off;
    }
    Some(settings)
}

/// Lists the path of every value that is not a group.
fn leaves(value: &Value, path: String, paths: &mut Vec<String>) {
    match value {
        Value::Object(group) => {
            for (name, value) in group {
                leaves(value, format!("{path}/{name}"), paths);
            }
        }
        _ => paths.push(path),
    }
}

/// `None` without a home folder, so nothing can be saved.
pub struct KeyFile(Option<PathBuf>);

impl KeyFile {
    /// `name` is the name of the file.
    pub fn new(name: &str) -> Self {
        Self(in_app_folder(name))
    }
}

impl KeyStore for KeyFile {
    fn load(&self) -> Option<Key> {
        let key = match fs::read_to_string(self.0.as_ref()?) {
            Ok(text) => Key::new(&text),
            Err(error) if error.kind() == io::ErrorKind::NotFound => return None,
            Err(_) => None,
        };
        if key.is_none() {
            tracing::warn!("saved key unreadable");
        }
        key
    }

    fn save(&self, key: &Key) -> io::Result<()> {
        write(self.0.as_deref(), key.reveal())
    }

    fn remove(&self) -> io::Result<()> {
        match fs::remove_file(self.0.as_ref().ok_or(io::ErrorKind::NotFound)?) {
            Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
            _ => Ok(()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::settings::{
        Appearance, CaptionStyle, Frame, Host, InfoItem, InfoTab, Layout, NameColors, Place,
        Translation,
    };
    use crate::domain::session::AudioSource;
    use std::os::unix::fs::PermissionsExt;

    fn test_folder(name: &str) -> PathBuf {
        env::temp_dir().join(format!("comment-smash-{name}-{}", std::process::id()))
    }

    #[test]
    fn saved_settings_load_again() {
        let folder = test_folder("settings");
        let store = SettingsFile(Some(folder.join("new folder/settings.yaml")));
        assert_eq!(store.load(), Settings::default());
        let mut settings = Settings {
            ask_before_quitting: false,
            appearance: Appearance::Dark,
            audio_source: AudioSource::Microphone,
            last_match: Some(["Arsenal".into(), "Real: \"Madrid\"".into()]),
            last_sheet: Some("/a folder/경기: 1.yaml".into()),
            match_info: true,
            info_delay: 90,
            info_tab: InfoTab::LiveText,
            info_item: InfoItem::MatchDetails,
            caption_size: 24,
            show_times: false,
            caption_style: CaptionStyle::Vivid,
            name_colors: NameColors::Club,
            clear_captions: false,
            clear_seconds: 300,
            korean_translation: KoreanMode::AfterCorrection,
            ..Settings::default()
        };
        settings.name_checking.is_on = true;
        settings.translation = Translation {
            context_captions: 0,
            temperature: 0.7,
            top_p: 0.8,
            top_k: 0,
            repetition_penalty: 1.1,
            max_tokens: 400,
        };
        settings.name_checking.model = "another".into();
        settings.transcription.model = "true: \"odd\" # name".into();
        settings.transcription.window_seconds = 6;
        settings.transcription.interval_seconds = 2;
        settings.omlx.host = Host::V6;
        settings.omlx.port = 9000;
        settings.workspace.layout = Layout::Columns2;
        settings.workspace.places = [
            Place::Docked(1),
            Place::Floating,
            Place::Hidden { was_floating: true },
            Place::Docked(0),
        ];
        settings.workspace.last_cells = [Some(1), None, None, Some(0)];
        settings.windows.main.size = Some((1300.0, 800.5));
        settings.windows.match_setup = Some((900.0, 600.0));
        settings.windows.settings = Some((1000.5, 650.0));
        settings.windows.panels[1] = Frame {
            position: Some((-200.0, 40.0)),
            size: Some((640.0, 420.0)),
        };
        for settings in [settings, Settings::default()] {
            store.save(&settings).unwrap();
            assert_eq!(store.load(), settings);
        }
        fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn the_first_settings_file_still_loads() {
        let settings = parse("schema_version: 1\nask_before_quitting: false\n").unwrap();
        let expected = Settings {
            ask_before_quitting: false,
            ..Settings::default()
        };
        assert_eq!(settings, expected);
    }

    #[test]
    fn an_invalid_value_resets_only_itself() {
        let settings = parse(
            "schema_version: 1\nask_before_quitting: maybe\ncaption_size: 900\nshow_times: false\n\
             caption_style: loud\nclear_captions: false\nclear_seconds: 7\nunknown: 1\nomlx:\n  host: example.com\n  port: 9000\n\
             korean_translation: after_correction\nname_checking:\n  is_on: maybe\n\
             translation:\n  temperature: 5\n  top_k: 40\n\
             transcription:\n  window_seconds: 7\n  interval_seconds: 2\n\
             workspace:\n  layout: rows2\n  places: [floating]\n",
        )
        .unwrap();
        let mut expected = Settings {
            show_times: false,
            clear_captions: false,
            ..Settings::default()
        };
        expected.omlx.port = 9000;
        expected.translation.top_k = 40;
        expected.transcription.interval_seconds = 2;
        expected.workspace.layout = Layout::Rows2;
        assert_eq!(settings, expected);
        for port in ["0", "65536", "-1", "abc"] {
            let yaml = format!("schema_version: 1\nomlx:\n  port: {port}\n");
            assert_eq!(parse(&yaml), Some(Settings::default()));
        }
    }

    #[test]
    fn unreadable_settings_are_ignored() {
        assert_eq!(parse(""), None);
        assert_eq!(parse("schema_version: ["), None);
        assert_eq!(parse("schema_version: 2\nshow_times: false\n"), None);
    }

    #[test]
    fn the_key_file_is_private_and_can_be_removed() {
        let folder = test_folder("key");
        let path = folder.join("omlx-key");
        let store = KeyFile(Some(path.clone()));
        assert_eq!(store.load(), None);
        store.remove().unwrap();
        // A leftover that others can read must not pass its permissions on.
        fs::create_dir_all(&folder).unwrap();
        fs::write(folder.join("omlx-key.partial"), "old").unwrap();
        let key = Key::new("secret").unwrap();
        store.save(&key).unwrap();
        let mode = fs::metadata(&path).unwrap().permissions().mode();
        assert_eq!(mode & 0o777, 0o600);
        assert_eq!(store.load(), Some(key));
        store.remove().unwrap();
        assert_eq!(store.load(), None);
        fs::remove_dir_all(folder).unwrap();
    }
}
