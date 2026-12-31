//! The panel grid, panel headers and the three caption panels.

use iced::widget::{
    Column, Row, Space, button, center, column, container, mouse_area, responsive, rich_text, row,
    scrollable, span, stack, text, tooltip,
};
use iced::{Alignment, Element, Fill, FillPortion, mouse, padding};

use super::sample::{self, Corrected};
use super::workspace::Panel;
use super::{
    App, GRID_ID, KoreanMode, Message, Session, caption_id, elapsed, info, list_id, style,
};
use crate::domain::audio::SAMPLE_RATE;

const GAP: f32 = 4.0;

type Captions<'a> = Column<'a, Message>;

pub fn grid(app: &App) -> Element<'_, Message> {
    let layout = app.settings.workspace.layout();
    let target = app.drag.and_then(|drag| drag.target(layout));
    let rows = (0..layout.rows()).map(|row| {
        Row::with_children((0..layout.columns()).map(|column| {
            let index = row * layout.columns() + column;
            container(cell(app, index, target == Some(index)))
                .padding(GAP)
                .width(FillPortion(1))
                .height(Fill)
                .into()
        }))
        .height(FillPortion(1))
        .into()
    });
    container(Column::with_children(rows))
        .id(GRID_ID)
        .width(Fill)
        .height(Fill)
        .into()
}

fn cell(app: &App, index: usize, is_target: bool) -> Element<'_, Message> {
    let panel = app.settings.workspace.panel_in(index);
    let content = match panel {
        Some(panel) => container(column![
            header(app, panel),
            container(Space::new())
                .width(Fill)
                .height(1)
                .style(style::line),
            body(app, panel)
        ]),
        None => center(
            text("Empty. Show or dock a panel, or drag one here.")
                .style(style::muted)
                .center(),
        )
        .padding(20),
    };
    let content = content.width(Fill).height(Fill).style(style::boxed);

    // A stack in every case, so that the panel keeps its scroll position during a drag.
    let mut layers = stack![content];
    let dragged = app.drag.map(|drag| drag.panel);
    if is_target && panel != dragged {
        let label = match panel {
            Some(panel) => format!("Swap with {}", panel.name()),
            None => "Move here".to_owned(),
        };
        layers = layers.push(
            center(
                container(text(label).size(18))
                    .padding([8, 14])
                    .style(style::drop_label),
            )
            .style(style::drop_target),
        );
    }
    layers.into()
}

fn header(app: &App, panel: Panel) -> Element<'_, Message> {
    let bar = row![
        name(panel),
        header_button(
            "⇄",
            "Move to next cell",
            (app.settings.workspace.layout().cells() > 1).then_some(Message::MoveToNext(panel))
        ),
        header_button("⧉", "Open in its own window", Some(Message::Float(panel))),
        header_button("✕", "Hide", Some(Message::Hide(panel))),
    ]
    .spacing(4)
    .align_y(Alignment::Center);
    mouse_area(container(bar).padding([4, 10]).style(style::surface))
        .on_press(Message::PressHeader(panel))
        .interaction(mouse::Interaction::Grab)
        .into()
}

/// The panel's name, and a label while its content is made up.
fn name(panel: Panel) -> Element<'static, Message> {
    let is_sample = matches!(panel, Panel::Corrected | Panel::Korean);
    let sample = is_sample.then(|| {
        text("Sample")
            .size(12)
            .style(style::muted)
            .wrapping(text::Wrapping::None)
    });
    row![
        text(panel.name())
            .font(style::BOLD)
            .wrapping(text::Wrapping::None),
        sample
    ]
    .spacing(8)
    .align_y(Alignment::Center)
    .width(Fill)
    .clip(true)
    .into()
}

fn header_button<'a>(
    symbol: &'a str,
    name: &'a str,
    message: Option<Message>,
) -> Element<'a, Message> {
    tooltip(
        button(text(symbol).center())
            .width(28)
            .padding([3, 0])
            .style(style::choice(false))
            .on_press_maybe(message),
        container(text(name).size(12))
            .padding([4, 8])
            .style(style::boxed),
        tooltip::Position::Bottom,
    )
    .into()
}

/// The header that follows the pointer during a drag.
pub fn dragged(panel: Panel) -> Element<'static, Message> {
    container(text(panel.name()).font(style::BOLD))
        .padding([8, 14])
        .style(style::drop_label)
        .into()
}

pub fn floating(app: &App, panel: Panel) -> Element<'_, Message> {
    let bar = row![
        name(panel),
        button("Dock")
            .padding([3, 10])
            .style(style::outlined(false))
            .on_press(Message::Dock(panel)),
    ]
    .align_y(Alignment::Center);
    column![
        container(bar).padding([4, 10]).style(style::surface),
        body(app, panel)
    ]
    .into()
}

fn body(app: &App, panel: Panel) -> Element<'_, Message> {
    let off = match panel {
        Panel::English => None,
        Panel::Corrected => (!app.name_checking).then_some("Turn on Name checking in More (⋯)."),
        Panel::Korean => {
            (app.korean == KoreanMode::Off).then_some("Turn on Korean translation in More (⋯).")
        }
        Panel::Info => (!app.settings.match_info).then_some("Turn on Match info in More (⋯)."),
    };
    if let Some(how) = off {
        return note(how);
    }
    if panel == Panel::Info {
        if app.info.choice().is_none() {
            return note("Choose a match before Start. Info follows it.");
        }
        return responsive(move |size| info::view(app, size.width)).into();
    }
    let Some(session) = &app.session else {
        return note("Captions appear here after Start.");
    };
    let ran = match panel {
        Panel::Corrected => session.name_checking,
        Panel::Korean => session.korean != KoreanMode::Off,
        _ => true,
    };
    if !ran {
        return note("This was off in the last session. Captions appear here after Start.");
    }
    captions(app, panel)
}

fn note(message: &str) -> Element<'_, Message> {
    center(text(message).style(style::muted).center())
        .padding(20)
        .into()
}

fn captions(app: &App, panel: Panel) -> Element<'_, Message> {
    let Some(session) = &app.session else {
        return Space::new().into();
    };
    let list = Column::new().spacing(6).padding(padding::all(10).right(18));
    let list = if panel == Panel::English {
        english(app, session, list)
    } else {
        samples(app, session, panel, list)
    };

    let list = scrollable(list.width(Fill))
        .id(list_id(panel))
        .width(Fill)
        .height(Fill)
        .on_scroll(move |view| {
            Message::Scrolled(
                panel,
                view.absolute_offset().y,
                view.absolute_offset_reversed().y,
            )
        });
    let latest = (!app.reading[panel as usize].following).then(|| {
        container(
            button("Latest")
                .padding([6, 16])
                .on_press(Message::Latest(panel)),
        )
        .center_x(Fill)
        .align_bottom(Fill)
        .padding(12)
    });
    stack![list].push(latest).into()
}

fn english<'a>(app: &'a App, session: &'a Session, mut list: Captions<'a>) -> Captions<'a> {
    let snapshot = &session.snapshot;
    for (index, caption) in snapshot.captions.iter().enumerate() {
        let content = if caption.confirmed {
            text(&*caption.text).size(app.settings.caption_size).into()
        } else {
            quiet(app, format!("{} (not confirmed)", caption.text))
        };
        list = list.push(caption.gap_before.map(missing));
        list = list.push(line(
            app,
            Panel::English,
            index,
            seconds(caption.start),
            content,
        ));
    }
    if let Some(tail) = &snapshot.tail {
        let space = if tail.confirmed.is_empty() { "" } else { " " };
        let muted = style::muted(&style::theme(app.display.mode)).color;
        let content = rich_text![
            span::<(), _>(&*tail.confirmed),
            span(format!(
                "{space}{}…",
                tail.provisional.trim_end_matches(['.', ','])
            ))
            .color_maybe(muted),
        ]
        .size(app.settings.caption_size);
        list = list.push(tail.gap_before.map(missing));
        list = list.push(line(
            app,
            Panel::English,
            snapshot.captions.len(),
            seconds(tail.start),
            content.into(),
        ));
    }
    list
}

fn seconds(samples: u64) -> u32 {
    (samples / SAMPLE_RATE) as u32
}

fn missing<'a>(millis: u64) -> Element<'a, Message> {
    gap(format!("{:.1} s of audio missing", millis as f64 / 1000.0))
}

fn samples<'a>(app: &App, session: &Session, panel: Panel, mut list: Captions<'a>) -> Captions<'a> {
    let confirmed = sample::confirmed_after(session.elapsed);
    // Name checking takes a moment, so its newest caption is still on the way.
    let shown = match panel {
        Panel::Corrected if session.is_running() => confirmed.saturating_sub(1),
        _ => confirmed,
    };
    for index in 0..shown {
        let caption = sample::caption(index);
        list = list.push(caption.gap_before.map(gap));
        let content: Element<'_, Message> = match panel {
            Panel::Corrected => corrected(app, caption),
            _ if session.is_running() && index + 1 == confirmed => quiet(app, "Translating…"),
            _ => match caption.korean {
                Some(korean) => text(unbroken_words(korean))
                    .size(app.settings.caption_size)
                    .into(),
                None => quiet(app, "Translation unavailable"),
            },
        };
        list = list.push(line(app, panel, index, sample::started_at(index), content));
    }
    list
}

fn line<'a>(
    app: &App,
    panel: Panel,
    index: usize,
    start: u32,
    content: Element<'a, Message>,
) -> Element<'a, Message> {
    let time = app.settings.show_times.then(|| {
        text(elapsed(start))
            .size(app.settings.caption_size as f32 * 0.75)
            .style(style::muted)
            .width(app.settings.caption_size as f32 * 2.4)
    });
    let line = container(row![time, container(content).width(Fill)].align_y(Alignment::Center))
        .id(caption_id(panel, index))
        .padding([3, 6]);
    let line = if app.highlighted == Some(index) {
        line.style(style::highlighted)
    } else {
        line
    };
    mouse_area(line)
        .on_press(Message::Highlight(panel, index))
        .into()
}

fn quiet<'a>(app: &App, words: impl text::IntoFragment<'a>) -> Element<'a, Message> {
    text(words)
        .size(app.settings.caption_size)
        .style(style::muted)
        .into()
}

fn corrected<'a>(app: &App, caption: &'static sample::Sample) -> Element<'a, Message> {
    match caption.corrected {
        Corrected::Unchanged => text(caption.english).size(app.settings.caption_size).into(),
        Corrected::Changed(marked) => {
            let parts: Vec<_> = marked
                .split('*')
                .enumerate()
                .map(|(index, part)| span::<(), _>(part).underline(index % 2 == 1))
                .collect();
            rich_text(parts).size(app.settings.caption_size).into()
        }
        Corrected::NotChecked => column![
            text(caption.english).size(app.settings.caption_size),
            text("Not checked")
                .size(app.settings.caption_size as f32 * 0.75)
                .style(style::muted)
        ]
        .into(),
    }
}

fn gap<'a>(label: impl text::IntoFragment<'a>) -> Element<'a, Message> {
    let rule = || {
        container(Space::new())
            .width(Fill)
            .height(1)
            .style(style::line)
    };
    row![rule(), text(label).size(12).style(style::muted), rule()]
        .spacing(10)
        .align_y(Alignment::Center)
        .into()
}

/// Joins the letters of each word, because Unicode lets a line break between Hangul syllables.
fn unbroken_words(korean: &str) -> String {
    const WORD_JOINER: char = '\u{2060}';
    let mut joined = String::with_capacity(korean.len() * 2);
    for letter in korean.chars() {
        if !letter.is_whitespace() && joined.ends_with(|last: char| !last.is_whitespace()) {
            joined.push(WORD_JOINER);
        }
        joined.push(letter);
    }
    joined
}

#[cfg(test)]
mod tests {
    #[test]
    fn korean_words_are_joined_but_not_the_spaces() {
        assert_eq!(
            super::unbroken_words("공을 잡아"),
            "공\u{2060}을 잡\u{2060}아"
        );
    }
}
