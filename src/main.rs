mod adapters;
mod app;
mod domain;
#[cfg(test)]
mod qualify;
mod ui;

use std::env;
use std::sync::Arc;

use adapters::settings_file::{KeyFile, SettingsFile};
use adapters::{
    capture::Capture, config, links::MacLinks, logging, omlx::Omlx, replay::Replay,
    rolling::Rolling,
};
use app::connection::Connection;
use app::session::{AudioInputs, Sessions};
use app::settings::Saver;
use app::status::Status;

fn main() -> iced::Result {
    let config = config::load();
    logging::start(config.as_ref().is_some_and(|config| config.debug_logs));
    tracing::info!(version = env!("CARGO_PKG_VERSION"), "launched");
    if config.is_none() {
        tracing::warn!("local config missing or unreadable");
    }
    let saver = Arc::new(Saver::new(Arc::new(SettingsFile::new())));
    let settings = saver.load();
    let omlx = Arc::new(Omlx::new(settings.omlx, None));
    let connection = Connection::new(
        omlx.clone(),
        Arc::new(KeyFile::new()),
        config.unwrap_or_default().omlx_key,
    );
    connection.connect(settings.omlx);
    let (status, reporter) = Status::new(omlx.clone());
    let sessions = Sessions::new(audio_inputs(), Arc::new(Rolling::new(omlx, reporter)));
    let services = ui::Services {
        saver: saver.clone(),
        sessions: Arc::new(sessions),
        connection: Arc::new(connection),
        links: Arc::new(MacLinks),
    };
    let before_quit = move || {
        saver.flush();
        logging::finish();
    };
    let result = ui::run(services, settings, status, before_quit.clone());
    before_quit();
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
