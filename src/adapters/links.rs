//! Opens things outside the app with the macOS `open` command.

use std::path::PathBuf;
use std::process::Command;

use super::{logging, markup, settings_file};
use crate::app::links::Links;
use crate::domain::session::AudioSource;

pub struct MacLinks;

fn show(folder: Option<PathBuf>) {
    let opened = folder.and_then(|folder| Command::new("/usr/bin/open").arg(folder).status().ok());
    if !opened.is_some_and(|status| status.success()) {
        tracing::warn!("folder not opened");
    }
}

impl Links for MacLinks {
    fn show_logs(&self) {
        show(logging::folder());
    }

    fn show_saved(&self) {
        show(settings_file::app_folder());
    }

    fn show_audio_setting(&self, source: AudioSource) {
        // Not a documented interface. With an unknown page, macOS opens Privacy & Security.
        let page = match source {
            AudioSource::SystemAudio => "Privacy_AudioCapture",
            AudioSource::Microphone => "Privacy_Microphone",
        };
        let address = format!("x-apple.systempreferences:com.apple.preference.security?{page}");
        let opened = Command::new("/usr/bin/open").arg(address).status();
        if !opened.is_ok_and(|status| status.success()) {
            tracing::warn!("audio setting not opened");
        }
    }

    fn open(&self, address: &str) {
        // Some addresses come from the web, and `open` would also run files and apps.
        if !markup::is_safe(address) {
            tracing::warn!("unsafe link not opened");
            return;
        }
        let opened = Command::new("/usr/bin/open").arg(address).status();
        if !opened.is_ok_and(|status| status.success()) {
            tracing::warn!("page not opened");
        }
    }
}
