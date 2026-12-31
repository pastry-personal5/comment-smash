//! Opens things outside the app with the macOS `open` command.

use std::process::Command;

use super::logging;
use crate::app::links::Links;

pub struct MacLinks;

impl Links for MacLinks {
    fn show_logs(&self) {
        let opened = logging::folder()
            .and_then(|folder| Command::new("/usr/bin/open").arg(folder).status().ok());
        if !opened.is_some_and(|status| status.success()) {
            tracing::warn!("log folder not opened");
        }
    }
}
