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
    capture::Capture, config, correction_file::CorrectionFile, guardian::Guardian,
    highlightly::Highlightly, links::MacLinks, logging, match_sheet::MatchSheets, omlx::Omlx,
    replay::Replay, rolling::Rolling, roster_files::RosterFiles, web::Web, wikipedia::Wikipedia,
};
use app::connection::{Connection, ServiceKey};
use app::match_list::MatchSource;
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
    let config = config.unwrap_or_default();
    let key = |file, config| Arc::new(ServiceKey::new(Arc::new(KeyFile::new(file)), config));
    let connection = Connection {
        service: omlx.clone(),
        key: key("omlx-key", config.omlx_key),
    };
    connection.connect(settings.omlx);
    let (status, reporter) = Status::new(omlx.clone());
    let web = Web::new();
    let highlightly_key = key("highlightly-key", config.highlightly_key);
    let highlightly = Highlightly::new(web.clone(), reporter.clone());
    let contact = config.wikipedia_contact.as_deref();
    let wikipedia = Wikipedia::new(web.clone(), contact, reporter.clone());
    let guardian = Guardian::new(web, config.guardian_key, reporter.clone());
    highlightly.set_key(highlightly_key.in_use().as_ref());
    let recognizer = Rolling::new(omlx.clone(), reporter.clone());
    let sessions = Sessions::new(audio_inputs(), Arc::new(recognizer), omlx, reporter);
    let services = ui::Services {
        saver: saver.clone(),
        sessions: Arc::new(sessions),
        connection: Arc::new(connection),
        links: Arc::new(MacLinks),
        match_source: Arc::new(highlightly.clone()),
        info_source: Arc::new(highlightly),
        live_source: Arc::new(guardian),
        roster_source: Arc::new(wikipedia),
        roster_store: Arc::new(RosterFiles::new()),
        sheets: Arc::new(MatchSheets),
        correction_store: Arc::new(CorrectionFile::new()),
        highlightly_key,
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
