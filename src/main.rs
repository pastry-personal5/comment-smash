mod adapters;
mod app;
mod ui;

use std::sync::Arc;

use adapters::logging;

fn main() -> iced::Result {
    logging::start();
    tracing::info!(version = env!("CARGO_PKG_VERSION"), "launched");
    let store = Arc::new(adapters::settings_file::SettingsFile::new());
    let result = ui::run(store, logging::finish);
    logging::finish();
    result
}
