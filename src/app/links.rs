//! Opens things outside the app.

use crate::domain::session::AudioSource;

pub trait Links: Send + Sync {
    /// Shows the folder with the logs in Finder.
    fn show_logs(&self);

    /// Shows the folder with the saved data in Finder.
    fn show_saved(&self);

    /// Shows where macOS allows or refuses the use of an audio source.
    fn show_audio_setting(&self, source: AudioSource);

    /// Opens an HTTPS page in the browser.
    fn open(&self, address: &str);
}
