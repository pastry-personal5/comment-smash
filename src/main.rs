mod adapters;
mod app;
mod domain;
#[cfg(test)]
mod qualify;
mod ui;

use std::env;
use std::sync::Arc;

use adapters::settings_file::SettingsFile;
use adapters::{capture::Capture, config, logging, omlx::Omlx, replay::Replay, rolling::Rolling};
use app::session::{AudioInputs, Sessions};
use app::status::Status;

fn main() -> iced::Result {
    let config = config::load();
    logging::start(config.as_ref().is_some_and(|config| config.debug_logs));
    tracing::info!(version = env!("CARGO_PKG_VERSION"), "launched");
    if config.is_none() {
        tracing::warn!("local config missing or unreadable");
    }
    let omlx = Arc::new(Omlx::new(config.unwrap_or_default().omlx_key.as_deref()));
    let (status, reporter) = Status::new(omlx.clone());
    let sessions = Sessions::new(audio_inputs(), Arc::new(Rolling::new(omlx, reporter)));
    let result = ui::run(
        Arc::new(SettingsFile::new()),
        Arc::new(sessions),
        status,
        logging::finish,
    );
    logging::finish();
    result
}

/// `--replay <file.wav>` plays a recording into every session instead of capturing audio.
fn audio_inputs() -> Arc<dyn AudioInputs> {
    let mut arguments = env::args_os().skip(1);
    if arguments
        .next()
        .is_some_and(|argument| argument == "--replay")
        && let Some(path) = arguments.next()
    {
        return Arc::new(Replay { path: path.into() });
    }
    Arc::new(Capture)
}
