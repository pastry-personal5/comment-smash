//! The two dialogs over Match setup: Advanced, and the editor of the auto-correction entries.

use iced::widget::{
    Column, Id, Space, button, column, container, row, scrollable, text, text_input,
};
use iced::{Alignment, Element, Fill, Size, padding};

use super::settings::Typed;
use super::{App, Dialog, Message, Topic, setup, shell, style};
use crate::app::corrections::Trouble;
use crate::domain::corrections::{Entry, List, Refusal};

pub const ADVANCED_WIDTH: f32 = 520.0;
/// Fits the smallest window.
pub const EDITOR_SIZE: Size = Size::new(760.0, 620.0);
const LISTS: [List; 2] = [List::English, List::Korean];

/// What the editor holds while it is open.
#[derive(Debug, Default)]
pub struct Editing {
    /// Both clubs, home first. A match list that arrives late cannot change them.
    pub teams: [String; 2],
    /// Whose entries are shown.
    pub side: usize,
    /// The new entry of each list, on both sides of the arrow.
    pub drafts: [[Typed; 2]; 2],
    pub refusal: Option<(List, Refusal)>,
    /// The Korean syllable that is not in its field yet.
    pub composing: Typed,
    /// The field it belongs to. `None` for a name that can only be read.
    pub composing_in: Option<Id>,
}

impl Editing {
    pub fn team(&self) -> &str {
        &self.teams[self.side]
    }
}

pub fn field_id(list: List, side: usize) -> Id {
    Id::from(format!("correction-{list:?}-{side}"))
}

impl App {
    /// Adds what was typed into one list. Returns whether nothing was refused.
    pub fn add_correction(&mut self, list: List) -> bool {
        let _ = self.keep_composed();
        let [heard, written] = &self.editing.drafts[list as usize];
        let heard = self.saved_words(list, &heard.0);
        let team = self.editing.team();
        let added = self.corrections.add(team, list, &heard, &written.0);
        self.editing.refusal = added.err().map(|refusal| (list, refusal));
        if added.is_ok() && self.corrections.can_change() {
            self.editing.drafts[list as usize] = Default::default();
        }
        added.is_ok()
    }

    /// Adds the entries that were typed on both sides but not added yet.
    pub fn add_typed_corrections(&mut self) -> bool {
        let _ = self.keep_composed();
        LISTS.into_iter().all(|list| {
            let draft = &self.editing.drafts[list as usize];
            let is_complete = draft.iter().all(|side| !side.0.trim().is_empty());
            !is_complete || self.add_correction(list)
        })
    }
}

fn done(message: Message) -> Element<'static, Message> {
    row![Space::new().width(Fill), button("Done").on_press(message)].into()
}

pub fn small<'a>(message: impl text::IntoFragment<'a>) -> text::Text<'a> {
    text(message).size(12).style(style::muted)
}

pub fn trouble<'a>(trouble: Trouble) -> text::Text<'a> {
    let message = match trouble {
        Trouble::Unreadable => {
            "The saved entries cannot be read, so none are used and none can be added. Repair or remove auto-correction.yaml in ~/Library/Application Support/Comment Smash, then open the app again."
        }
        Trouble::NotSaved => "The last change could not be saved. It works until you quit.",
    };
    text(message).style(text::danger)
}

pub fn refused<'a>(refusal: Refusal) -> text::Text<'a> {
    let message = match refusal {
        Refusal::Empty => "Fill in both sides.",
        Refusal::Duplicate => "These words already have an entry. Change or delete that one.",
        Refusal::NoChange => "Both sides are the same.",
        Refusal::NotKorean => "Write the Korean side in whole Hangul syllables, such as 사카.",
    };
    text(message).size(12).style(text::danger)
}

pub fn conflict<'a>(other: &str, home: &str) -> text::Text<'a> {
    small(format!(
        "{other} has another entry for this. In this match, the one of {home} is used."
    ))
}

pub fn advanced(app: &App) -> Element<'_, Message> {
    let choice = app.matches.choice.as_ref();
    let counts = choice.map(|choice| {
        let count = |team: &str| {
            let entries = app.corrections.of(team);
            match entries.english.len() + entries.korean.len() {
                1 => format!("{team}: 1 entry"),
                count => format!("{team}: {count} entries"),
            }
        };
        let (home, away) = (count(choice.home.name()), count(choice.away.name()));
        small(format!("{home} · {away}"))
    });
    let heading = text("Auto-correction").size(15).font(style::BOLD);
    let correction = style::card(
        shell::with_help(heading.into(), Topic::AutoCorrection, app.display),
        column![
            counts,
            button("Edit auto-correction…")
                .style(style::outlined(false))
                .on_press(Message::Open(Dialog::Corrections)),
        ]
        .spacing(10),
    );
    let label = if app.korean_credits_open {
        "Hide Korean pages"
    } else {
        "Show Korean pages"
    };
    let korean = style::card(
        text("Korean names").size(15).font(style::BOLD).into(),
        column![
            small("The Korean Wikipedia pages that gave the names."),
            button(label)
                .style(style::outlined(app.korean_credits_open))
                .on_press(Message::KoreanCredits),
            app.korean_credits_open.then(|| setup::korean_credits(app)),
        ]
        .spacing(10),
    );
    column![
        text("Advanced squad settings").size(17).font(style::BOLD),
        correction,
        korean,
        done(Message::CloseDialog),
    ]
    .spacing(14)
    .into()
}

pub fn editor(app: &App) -> Element<'_, Message> {
    let editing = &app.editing;
    let tabs = editing.teams.iter().enumerate().map(|(side, team)| {
        button(text(team))
            .style(style::outlined(side == editing.side))
            .on_press(Message::CorrectionTeam(side))
            .into()
    });
    let state = match app.corrections.trouble {
        Some(trouble) => self::trouble(trouble),
        None => small(format!(
            "Saved for {team}, and used in every match of {team}.",
            team = editing.team()
        )),
    };
    column![
        row![
            text("Edit auto-correction")
                .size(17)
                .font(style::BOLD)
                .width(Fill),
            button("Quick Edit")
                .style(style::outlined(false))
                .on_press(Message::Open(Dialog::Quick)),
        ]
        .align_y(Alignment::Center),
        row(tabs).spacing(8),
        list(app, List::English),
        list(app, List::Korean),
        row![
            container(state.size(12)).width(Fill),
            button("Done").on_press(Message::FinishCorrections)
        ]
        .spacing(12)
        .align_y(Alignment::Center),
    ]
    .spacing(12)
    .into()
}

fn list(app: &App, list: List) -> Element<'_, Message> {
    let (title, about, hints) = match list {
        List::English => (
            "English → Corrected English",
            "Changes misheard words, also with Name checking off.",
            ["Heard as, such as Sacker", "Correct to, such as Saka"],
        ),
        List::Korean => (
            "English → Korean",
            "An English word sets the spelling in translations. Other Korean words are replaced there.",
            ["Saka, or a Korean word", "Korean, such as 사카"],
        ),
    };
    let editing = &app.editing;
    let entries = app.corrections.of(editing.team());
    let other = app.corrections.of(&editing.teams[1 - editing.side]);
    let mut lines = Column::new().spacing(4).padding(padding::right(14));
    if entries.list(list).is_empty() {
        lines = lines.push(small("No entries yet."));
    }
    for (index, entry) in entries.list(list).iter().enumerate() {
        let conflict = other.disagree(list, entry).then(|| {
            let [home, away] = &editing.teams;
            let other = [away, home][editing.side];
            conflict(other, home)
        });
        lines = lines.push(line(list, index, entry, conflict.map(Into::into)));
    }
    let can_change = app.corrections.can_change();
    let draft = &editing.drafts[list as usize];
    let field = |side: usize| {
        let field = text_input(hints[side], &draft[side].0)
            .on_input_maybe(
                can_change
                    .then_some(move |typed| Message::CorrectionTyped(list, side, Typed(typed))),
            )
            .on_submit(Message::AddCorrection(list));
        field.id(field_id(list, side))
    };
    let refusal = editing.refusal.filter(|(refused, _)| *refused == list);
    let refusal = refusal.map(|(_, refusal)| refused(refusal));
    let body = column![
        small(about),
        scrollable(lines).width(Fill).height(Fill),
        row![
            field(0),
            text("→"),
            field(1),
            button("Add")
                .style(style::outlined(false))
                .on_press_maybe(can_change.then_some(Message::AddCorrection(list))),
        ]
        .spacing(8)
        .align_y(Alignment::Center),
        refusal,
    ]
    .spacing(8);
    style::card(text(title).size(15).font(style::BOLD).into(), body)
        .height(Fill)
        .into()
}

fn line<'a>(
    list: List,
    index: usize,
    entry: &Entry,
    conflict: Option<Element<'a, Message>>,
) -> Element<'a, Message> {
    let pair = row![
        text(entry.heard.clone()).width(Fill),
        text("→"),
        text(entry.written.clone()).width(Fill),
        button(text("Delete").size(12))
            .padding([3, 10])
            .style(style::outlined(false))
            .on_press(Message::DeleteCorrection(list, index)),
    ]
    .spacing(8)
    .align_y(Alignment::Center);
    column![pair, conflict].spacing(2).into()
}
