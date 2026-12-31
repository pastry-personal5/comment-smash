//! Keeps the settings in `~/Library/Application Support/Comment Smash/settings.yaml`.

use std::path::PathBuf;
use std::{env, fs, io};

use crate::app::settings::{Settings, SettingsStore};

pub struct SettingsFile {
    /// `None` without a home folder, so nothing can be saved.
    path: Option<PathBuf>,
}

impl SettingsFile {
    pub fn new() -> Self {
        let path = env::home_dir()
            .map(|home| home.join("Library/Application Support/Comment Smash/settings.yaml"));
        Self { path }
    }
}

impl SettingsStore for SettingsFile {
    fn load(&self) -> Settings {
        let Some(path) = &self.path else {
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

    fn save(&self, settings: Settings) -> io::Result<()> {
        let path = self.path.as_ref().ok_or(io::ErrorKind::NotFound)?;
        if let Some(folder) = path.parent() {
            fs::create_dir_all(folder)?;
        }
        // Renaming replaces the file in one step, so a crash never leaves half of one.
        let partial = path.with_extension("yaml.partial");
        fs::write(&partial, format(settings))?;
        fs::rename(partial, path)
    }
}

// shortcut: reads and writes flat `key: value` lines only, use a YAML library when more is saved.
fn format(settings: Settings) -> String {
    format!(
        "schema_version: 1\nask_before_quitting: {}\n",
        settings.ask_before_quitting
    )
}

fn parse(yaml: &str) -> Option<Settings> {
    let value = |key| {
        yaml.lines()
            .filter_map(|line| line.split_once(':'))
            .find(|(name, _)| *name == key)
            .map(|(_, value)| value.trim())
    };
    if value("schema_version") != Some("1") {
        return None;
    }
    Some(Settings {
        ask_before_quitting: value("ask_before_quitting")?.parse().ok()?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn saved_settings_load_again() {
        let folder = env::temp_dir().join(format!("comment-smash-test-{}", std::process::id()));
        let store = SettingsFile {
            path: Some(folder.join("new folder/settings.yaml")),
        };
        assert_eq!(store.load(), Settings::default());
        let settings = Settings {
            ask_before_quitting: false,
        };
        store.save(settings).unwrap();
        assert_eq!(store.load(), settings);
        fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn unreadable_settings_are_ignored() {
        assert_eq!(parse(""), None);
        assert_eq!(
            parse("schema_version: 2\nask_before_quitting: false\n"),
            None
        );
        assert_eq!(
            parse("schema_version: 1\nask_before_quitting: maybe\n"),
            None
        );
    }
}
