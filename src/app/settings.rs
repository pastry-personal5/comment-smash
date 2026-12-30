//! The viewer's choices that last between launches.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Settings {
    pub ask_before_quitting: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            ask_before_quitting: true,
        }
    }
}

pub trait SettingsStore: Send + Sync {
    /// The saved settings, or the first-launch ones if they are missing or unreadable.
    fn load(&self) -> Settings;

    fn save(&self, settings: Settings) -> std::io::Result<()>;
}
