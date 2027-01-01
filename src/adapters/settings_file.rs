//! Turns the settings into rows and back, reads the `settings.yaml` of earlier versions, and keeps
//! the keys typed in the app in files of their own.

use std::collections::BTreeMap;
use std::io::Write;
use std::os::unix::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};
use std::{env, fs, io};

use serde_json::Value;

use crate::app::connection::{Key, KeyStore};
use crate::app::settings::{KoreanMode, Settings};

const SCHEMA_VERSION: u32 = 1;

pub fn app_folder() -> Option<PathBuf> {
    Some(env::home_dir()?.join("Library/Application Support/Comment Smash"))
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

/// Every value as JSON, by its path.
pub fn to_rows(settings: &Settings) -> BTreeMap<String, String> {
    let values = serde_json::to_value(settings).unwrap_or_default();
    let row = |path: String| {
        let value = values.pointer(&path)?.to_string();
        Some((path, value))
    };
    paths().into_iter().filter_map(row).collect()
}

/// `None` without any rows.
pub fn from_rows(rows: &BTreeMap<String, String>) -> Option<Settings> {
    // What is not JSON becomes a null, which no setting but an empty one takes.
    let value = |path: &str| Some(serde_json::from_str(rows.get(path)?).unwrap_or_default());
    (!rows.is_empty()).then(|| restore(value))
}

pub fn parse(yaml: &str) -> Option<Settings> {
    let saved: Value = serde_saphyr::from_str(yaml).ok()?;
    (saved["schema_version"] == SCHEMA_VERSION)
        .then(|| restore(|path| saved.pointer(path).cloned()))
}

/// Takes each saved value that is valid, and the first-launch one for the rest.
fn restore(saved: impl Fn(&str) -> Option<Value>) -> Settings {
    let mut settings = Settings::default();
    let mut values = serde_json::to_value(&settings).unwrap_or_default();
    for path in paths() {
        let (Some(new), Some(value)) = (saved(&path), values.pointer_mut(&path)) else {
            continue;
        };
        let old = std::mem::replace(value, new);
        match serde_json::from_value::<Settings>(values.clone()) {
            Ok(changed) if changed.is_valid() => settings = changed,
            _ => {
                tracing::warn!(setting = path, "saved setting invalid, using the default");
                if let Some(value) = values.pointer_mut(&path) {
                    *value = old;
                }
            }
        }
    }
    // Only data edited by hand can say this.
    if !settings.name_checking.is_on && settings.korean_translation == KoreanMode::AfterCorrection {
        settings.korean_translation = KoreanMode::Off;
    }
    settings
}

/// The path of every setting.
fn paths() -> Vec<String> {
    let values = serde_json::to_value(Settings::default()).unwrap_or_default();
    let mut paths = Vec::new();
    leaves(&values, String::new(), &mut paths);
    paths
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
        Self(app_folder().map(|folder| folder.join(name)))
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
    use crate::app::settings::Layout;
    use std::os::unix::fs::PermissionsExt;

    fn test_folder(name: &str) -> PathBuf {
        env::temp_dir().join(format!("comment-smash-{name}-{}", std::process::id()))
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
