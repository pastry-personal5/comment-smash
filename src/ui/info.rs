//! The Info panel: match strip, Match data with its sidebar, and Live text.

use iced::widget::{Column, button, column, container, pick_list, row, scrollable, text};
use iced::{Element, Fill, FillPortion};

use super::{App, Message, sample, style};

const NARROW: f32 = 420.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InfoTab {
    MatchData,
    LiveText,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InfoItem {
    Lineups,
    Events,
    Statistics,
    Table,
    Form,
    MatchDetails,
}

impl InfoItem {
    const ALL: [Self; 6] = [
        Self::Lineups,
        Self::Events,
        Self::Statistics,
        Self::Table,
        Self::Form,
        Self::MatchDetails,
    ];
}

impl std::fmt::Display for InfoItem {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Lineups => "Lineups",
            Self::Events => "Events",
            Self::Statistics => "Statistics",
            Self::Table => "Table",
            Self::Form => "Form",
            Self::MatchDetails => "Match details",
        })
    }
}

pub fn view(app: &App, width: f32) -> Element<'_, Message> {
    let size = app.settings.caption_size as f32;
    let small = size * 0.75;
    let tab = |tab, name| {
        button(name)
            .padding([4, 12])
            .style(style::outlined(app.info_tab == tab))
            .on_press(Message::InfoTab(tab))
    };
    let strip = column![
        text("Arsenal  1 – 0  Ipswich")
            .size(size * 1.15)
            .font(style::BOLD),
        text("67′ · Second half").size(size),
        text("Kickoff 15:00 · Started about 15:02")
            .size(small)
            .style(style::muted),
        row![
            tab(InfoTab::MatchData, "Match data"),
            tab(InfoTab::LiveText, "Live text"),
        ]
        .spacing(6),
    ]
    .spacing(4)
    .padding(10);

    let narrow = width < NARROW;
    let content = match app.info_tab {
        InfoTab::LiveText => live_text(size),
        InfoTab::MatchData => match app.info_item {
            InfoItem::Lineups => lineups(size, narrow),
            InfoItem::Events => pairs(&sample::EVENTS, size, 1),
            InfoItem::Statistics => statistics(size),
            InfoItem::Table => table(size),
            InfoItem::Form => pairs(&sample::FORM, size, 4),
            InfoItem::MatchDetails => pairs(&sample::DETAILS, size, 3),
        },
    };
    let content = scrollable(container(content).padding(10).width(Fill)).height(Fill);
    let main: Element<'_, Message> = match app.info_tab {
        InfoTab::LiveText => content.into(),
        InfoTab::MatchData if narrow => column![
            container(pick_list(
                InfoItem::ALL,
                Some(app.info_item),
                Message::InfoItem
            ))
            .padding([0, 10]),
            content
        ]
        .into(),
        InfoTab::MatchData => row![
            // Short panels, such as in 3 rows, cannot fit every item.
            scrollable(
                Column::with_children(InfoItem::ALL.map(|item| {
                    button(text(item.to_string()))
                        .width(Fill)
                        .padding([5, 8])
                        .style(style::choice(app.info_item == item))
                        .on_press(Message::InfoItem(item))
                        .into()
                }))
                .padding(4),
            )
            .width(120)
            .height(Fill),
            content
        ]
        .into(),
    };
    let footer = row![
        text("Updated 16:24 · Sample data")
            .size(12)
            .style(style::muted)
            .width(Fill),
        // No link opens until the app has a link opener.
        button(text("Open BBC Sport").size(12))
            .padding([2, 8])
            .style(style::outlined(false)),
    ]
    .padding([6, 10]);
    column![
        strip,
        container(main).height(Fill),
        container(footer).style(style::surface)
    ]
    .into()
}

fn lineups<'a>(size: f32, narrow: bool) -> Element<'a, Message> {
    let clubs = sample::LINEUPS.map(|(club, formation, lines, substitutes)| {
        let mut lineup = column![
            text(club).size(size).font(style::BOLD),
            text(format!("Starting formation {formation}"))
                .size(size * 0.75)
                .style(style::muted),
        ]
        .spacing(4)
        .width(FillPortion(1));
        for line in lines {
            lineup = lineup.push(text(*line).size(size));
        }
        lineup
            .push(text("Substitutes").size(size * 0.75).style(style::muted))
            .push(text(substitutes).size(size))
            .into()
    });
    if narrow {
        Column::with_children(clubs).spacing(16).into()
    } else {
        iced::widget::Row::with_children(clubs).spacing(16).into()
    }
}

/// Rows of a short label and its text. `label` is the label's share of the width, out of 10.
fn pairs(rows: &'static [[&str; 2]], size: f32, label: u16) -> Element<'static, Message> {
    let label = if label == 1 { 2 } else { label };
    Column::with_children(rows.iter().map(|[name, value]| {
        row![
            text(*name)
                .size(size)
                .style(style::muted)
                .width(FillPortion(label)),
            text(*value).size(size).width(FillPortion(10 - label)),
        ]
        .spacing(8)
        .into()
    }))
    .spacing(6)
    .into()
}

fn statistics<'a>(size: f32) -> Element<'a, Message> {
    let line = |[name, home, away]: [&'a str; 3], font| {
        row![
            text(name).size(size).width(FillPortion(5)),
            text(home).size(size).font(font).width(FillPortion(3)),
            text(away).size(size).font(font).width(FillPortion(3)),
        ]
        .spacing(8)
        .into()
    };
    Column::with_children(
        std::iter::once(line(["", "Arsenal", "Ipswich"], style::BOLD)).chain(
            sample::STATISTICS
                .into_iter()
                .map(|values| line(values, style::REGULAR)),
        ),
    )
    .spacing(6)
    .into()
}

fn table<'a>(size: f32) -> Element<'a, Message> {
    let line = |[position, club, played, difference, points]: [&'a str; 5], playing: bool| {
        let font = if playing { style::BOLD } else { style::REGULAR };
        let club = if playing {
            format!("{club} (playing now)")
        } else {
            club.to_owned()
        };
        let value = |value, share| {
            text(value)
                .size(size)
                .font(font)
                .width(FillPortion(share))
                .into()
        };
        iced::widget::Row::with_children([
            value(position.to_owned(), 1),
            value(club, 6),
            value(played.to_owned(), 2),
            value(difference.to_owned(), 2),
            value(points.to_owned(), 2),
        ])
        .spacing(6)
        .into()
    };
    Column::with_children(
        std::iter::once(line(["", "Club", "Played", "GD", "Points"], false)).chain(
            sample::TABLE
                .into_iter()
                .map(|(values, playing)| line(values, playing)),
        ),
    )
    .spacing(6)
    .into()
}

fn live_text<'a>(size: f32) -> Element<'a, Message> {
    let posts = sample::POSTS.map(|[time, title, body]| {
        column![
            row![
                text(time).size(size * 0.75).style(style::muted),
                text(title).size(size).font(style::BOLD)
            ]
            .spacing(8),
            text(body).size(size),
        ]
        .spacing(2)
        .into()
    });
    column![
        text("Arsenal v Ipswich: sample live blog")
            .size(size)
            .font(style::BOLD),
        text("By a sample writer")
            .size(size * 0.75)
            .style(style::muted),
        Column::with_children(posts).spacing(12),
    ]
    .spacing(8)
    .into()
}
