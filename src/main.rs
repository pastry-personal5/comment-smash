mod adapters;
mod app;
mod ui;

use std::sync::Arc;

fn main() -> iced::Result {
    ui::run(Arc::new(adapters::settings_file::SettingsFile::new()))
}
