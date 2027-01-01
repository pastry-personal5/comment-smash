//! Says which saved data was lost to a damaged file.

use iced::Element;
use iced::widget::{button, column, row, text};

use super::{App, Message, style};
use crate::app::storage::Lost;

pub const WIDTH: f32 = 520.0;

pub fn view(app: &App) -> Element<'_, Message> {
    let files = app.services.set_aside.iter().map(|one| {
        let lost = match one.lost {
            Lost::Everything => "Settings, auto-correction entries and saved squads were reset.",
            Lost::Settings => "Settings were reset.",
            Lost::Corrections => "Auto-correction entries were reset.",
        };
        let file = text(format!("Kept as {}", one.file)).size(12);
        column![lost, file.style(style::muted)].spacing(4).into()
    });
    column![
        text("Saved data was damaged").size(17).font(style::BOLD),
        text("Comment Smash could not read it, so it kept the damaged file and started again."),
        column(files).spacing(10),
        row![
            button("Show in Finder")
                .style(style::outlined(false))
                .on_press(Message::ShowSaved),
            iced::widget::space::horizontal(),
            button("Done").on_press(Message::CloseDialog),
        ],
    ]
    .spacing(14)
    .into()
}
