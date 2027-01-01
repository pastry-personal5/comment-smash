mod adapters;
mod app;
mod domain;
#[cfg(test)]
mod qualify;
mod ui;

use std::env;
use std::rc::Rc;
use std::sync::Arc;

use adapters::settings_file::KeyFile;
use adapters::{
    capture::Capture, config, database, guardian::Guardian, highlightly::Highlightly,
    links::MacLinks, logging, match_sheet::MatchSheets, omlx::Omlx, player::MacPlayer,
    recorder::FileRecorder, recordings, recordings::Recordings, replay::Replay, rolling::Rolling,
    web::Web, wikipedia::Wikipedia,
};
use app::connection::{Connection, ServiceKey};
use app::match_list::MatchSource;
use app::recordings::Recorder;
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
    let (database, set_aside) = database::open();
    let database = Arc::new(database);
    let saver = Arc::new(Saver::new(database.clone()));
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
    let recorder = Arc::new(FileRecorder::new(recordings::root(), database.clone()));
    let library = Recordings::new(recordings::root(), database.clone(), recorder.state());
    let replay = replay();
    let is_replay = replay.is_some();
    let inputs = replay.unwrap_or_else(|| Arc::new(Capture));
    let recognizer = Arc::new(recognizer);
    let sessions = Sessions::new(inputs, recognizer, omlx, reporter, recorder.clone());
    let services = ui::Services {
        saver: saver.clone(),
        sessions: Arc::new(sessions),
        connection: Arc::new(connection),
        links: Arc::new(MacLinks),
        match_source: Arc::new(highlightly.clone()),
        info_source: Arc::new(highlightly),
        live_source: Arc::new(guardian),
        roster_source: Arc::new(wikipedia),
        roster_store: database.clone(),
        sheets: Arc::new(MatchSheets),
        correction_store: database,
        highlightly_key,
        recorder: recorder.clone(),
        library: Arc::new(library),
        player: Rc::new(MacPlayer::default()),
        is_replay,
        set_aside,
    };
    let before_quit = move || {
        recorder.finish();
        saver.flush();
        logging::finish();
    };
    let result = ui::run(services, settings, status, before_quit.clone());
    before_quit();
    result
}

/// `--replay <file.wav>` plays a recording into every session instead of capturing audio.
fn replay() -> Option<Arc<dyn AudioInputs>> {
    let mut arguments = env::args_os().skip(1);
    arguments.next().filter(|argument| argument == "--replay")?;
    let path = arguments.next()?.into();
    Some(Arc::new(Replay { path }))
}
