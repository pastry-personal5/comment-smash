//! The panel grid, panel headers and the three caption panels.

use std::ops::Range;
use std::sync::Arc;

use iced::gradient::Linear;
use iced::widget::{
    Column, Row, Space, button, center, column, container, mouse_area, responsive, rich_text, row,
    scrollable, span, stack, text, tooltip,
};
use iced::{
    Alignment, Background, Color, Element, Fill, FillPortion, Padding, Theme, mouse, padding,
};

use super::style::Vivid;
use super::workspace::Panel;
use super::{App, GRID_ID, Message, Session, caption_id, elapsed, info, list_id, style};
use crate::app::settings::{CaptionStyle, KoreanMode, NameColors, TRANSLATION_MODEL};
use crate::domain::audio::SAMPLE_RATE;
use crate::domain::captions::Caption;
use crate::domain::marks::{Kind, Mark};
use crate::domain::roster::ClubRoster;
use crate::domain::session::{Check, Checks, Translation, Translations};

const GAP: f32 = 4.0;
const VIVID_LINE_HEIGHT: f32 = 1.5;

type Captions<'a> = Column<'a, Message>;
type Span<'a> = text::Span<'a, ()>;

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

fn name(panel: Panel) -> Element<'static, Message> {
    let name = text(panel.name())
        .font(style::BOLD)
        .wrapping(text::Wrapping::None);
    container(name).width(Fill).clip(true).into()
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
        Panel::Corrected if app.matches.choice.is_none() => {
            Some("Choose a match before Start. Names are checked against its squads.")
        }
        Panel::Corrected => {
            let is_used = app.settings.name_checking.is_on
                || app
                    .corrections
                    .rules(app.matches.choice.as_ref())
                    .corrects_english();
            (!is_used).then_some(
                "Turn on Name checking in More (⋯), or add auto-correction entries in Match setup.",
            )
        }
        Panel::Korean => (app.settings.korean_translation == KoreanMode::Off)
            .then_some("Turn on Korean translation in More (⋯)."),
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
    let needs_match = panel == Panel::Korean
        && app.settings.korean_translation == KoreanMode::AfterCorrection
        && app.matches.choice.is_none();
    let needs_match =
        needs_match.then_some("Choose a match before Start. After correction needs its squads.");
    let Some(session) = &app.session else {
        return note(needs_match.unwrap_or("Captions appear here after Start."));
    };
    let ran = match panel {
        Panel::Corrected => session.name_checking || session.snapshot.checks.is_some(),
        Panel::Korean => session.korean != KoreanMode::Off,
        _ => true,
    };
    if !ran {
        return note(
            needs_match
                .unwrap_or("This was off in the last session. Captions appear here after Start."),
        );
    }
    if panel == Panel::Corrected && session.snapshot.checks.is_none() {
        return note(
            "The squads were not ready at Start, so names are not checked in this session.",
        );
    }
    if panel == Panel::Korean && session.snapshot.translations.is_none() {
        return note(
            "The squads were not ready at Start. After correction needs them, so nothing is translated in this session.",
        );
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
    let snapshot = &session.snapshot;
    let look = Look::new(app, session, panel);
    let list = match (panel, &snapshot.checks, &snapshot.translations) {
        (Panel::Corrected, Some(checks), _) => corrected(&look, checks, list),
        (Panel::Korean, _, Some(translations)) => korean(&look, translations, list),
        _ => english(&look, list),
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

/// How one caption panel draws its captions.
struct Look<'a> {
    app: &'a App,
    session: &'a Session,
    panel: Panel,
    /// The captions that are not cleared.
    visible: Range<usize>,
    /// The colors, if the style is Vivid.
    vivid: Option<Vivid>,
}

impl<'a> Look<'a> {
    fn new(app: &'a App, session: &'a Session, panel: Panel) -> Self {
        let clubs = match (&session.players, app.settings.name_colors) {
            (Some(players), NameColors::Club) => {
                players.clubs.each_ref().map(ClubRoster::known_club)
            }
            _ => [None; 2],
        };
        let is_vivid = app.settings.caption_style == CaptionStyle::Vivid;
        Self {
            app,
            session,
            panel,
            visible: session.pages.visible(panel as usize),
            vivid: is_vivid.then(|| style::vivid(app.display.mode, clubs)),
        }
    }

    fn size(&self) -> u32 {
        self.app.settings.caption_size
    }

    fn is_simple(&self) -> bool {
        self.app.settings.caption_style == CaptionStyle::Simple
    }

    /// Simple has no gray text.
    fn quiet_style(&self) -> fn(&Theme) -> text::Style {
        if self.is_simple() {
            text::default
        } else {
            style::muted
        }
    }

    fn quiet(&self, words: impl text::IntoFragment<'a>) -> Element<'a, Message> {
        let words = text(words).size(self.size());
        words.style(self.quiet_style()).into()
    }

    fn not_confirmed(&self, caption: &Caption) -> Element<'a, Message> {
        self.quiet(format!("{} (not confirmed)", caption.text))
    }

    /// A finished caption. `changed` holds the corrected names in it.
    fn words(&self, words: &'a Arc<str>, changed: &[Range<usize>]) -> Element<'a, Message> {
        let spans = match &self.vivid {
            Some(vivid) => {
                let marks = self.session.marks.get(words).map_or(&[][..], Vec::as_slice);
                colored(words, marks, changed, vivid, self.size())
            }
            None if changed.is_empty() && self.panel != Panel::Korean => {
                return text(&**words).size(self.size()).into();
            }
            None => underlined(words, changed),
        };
        self.rich(spans)
    }

    fn rich(&self, mut spans: Vec<Span<'a>>) -> Element<'a, Message> {
        if self.panel == Panel::Korean {
            join_words(&mut spans);
        }
        let words = rich_text(spans).size(self.size());
        match self.vivid {
            // Room for the lines under the words.
            Some(_) => words.line_height(VIVID_LINE_HEIGHT).into(),
            None => words.into(),
        }
    }

    fn gap(&self, millis: u64) -> Element<'a, Message> {
        let rule = || {
            container(Space::new())
                .width(Fill)
                .height(1)
                .style(style::line)
        };
        let label = format!("{:.1} s of audio missing", millis as f64 / 1000.0);
        let label = text(label).size(12).style(self.quiet_style());
        row![rule(), label, rule()]
            .spacing(10)
            .align_y(Alignment::Center)
            .into()
    }

    /// Adds the caption `index` with its time, and the gap in the audio before it.
    fn push(
        &self,
        list: Captions<'a>,
        index: usize,
        (start, gap): (u64, Option<u64>),
        content: Element<'a, Message>,
    ) -> Captions<'a> {
        let size = self.size() as f32;
        let time = self.app.settings.show_times.then(|| {
            let time = text(elapsed((start / SAMPLE_RATE) as u32)).size(size * 0.75);
            match &self.vivid {
                Some(vivid) => {
                    let color = vivid.badges[index % vivid.badges.len()];
                    let time = time.font(style::BOLD).wrapping(text::Wrapping::None);
                    let badge = container(time)
                        .padding(padding::vertical(1).horizontal(size * 0.3))
                        .style(style::badge(color));
                    // Room for hours, so that the words never move.
                    container(badge).width(size * 3.6)
                }
                None => container(time.style(self.quiet_style())).width(size * 2.4),
            }
        });
        let line = container(row![time, container(content).width(Fill)].align_y(Alignment::Center))
            .id(caption_id(self.panel, index))
            .padding([3, 6]);
        let line = if self.app.highlighted == Some(index) {
            line.style(match self.vivid {
                Some(_) => style::vivid_highlighted,
                None => style::highlighted,
            })
        } else {
            line
        };
        let line = mouse_area(line).on_press(Message::Highlight(self.panel, index));
        list.push(gap.map(|millis| self.gap(millis))).push(line)
    }
}

fn english<'a>(look: &Look<'a>, mut list: Captions<'a>) -> Captions<'a> {
    let snapshot = &look.session.snapshot;
    let captions = snapshot.captions.iter().enumerate();
    for (index, caption) in captions.skip(look.visible.start) {
        let content = if caption.confirmed {
            look.words(&caption.text, &[])
        } else {
            look.not_confirmed(caption)
        };
        let place = (caption.start, caption.gap_before);
        list = look.push(list, index, place, content);
    }
    let tail = snapshot.tail.as_ref();
    // Words that can still change are not shown in Simple.
    if let Some(tail) = tail.filter(|tail| !look.is_simple() || !tail.confirmed.is_empty()) {
        let space = if tail.confirmed.is_empty() { "" } else { " " };
        let provisional = tail.provisional.trim_end_matches(['.', ',']);
        let content = match &look.vivid {
            Some(vivid) => {
                let marks = &look.session.tail_marks;
                let mut spans = colored(&tail.confirmed, marks, &[], vivid, look.size());
                let live = span(format!("{provisional}…")).color(vivid.live);
                spans.extend([span(space), live.underline(true)]);
                look.rich(spans)
            }
            None if look.is_simple() => text(&*tail.confirmed).size(look.size()).into(),
            None => {
                let muted = style::muted(&style::theme(look.app.display.mode)).color;
                let live = span(format!("{space}{provisional}…")).color_maybe(muted);
                look.rich(vec![span(&*tail.confirmed), live])
            }
        };
        let place = (tail.start, tail.gap_before);
        list = look.push(list, snapshot.captions.len(), place, content);
    }
    list
}

/// Captions in transcript order, up to the first one whose check is not finished.
fn corrected<'a>(look: &Look<'a>, checks: &'a Checks, mut list: Captions<'a>) -> Captions<'a> {
    if checks.model_missing {
        let message = "oMLX does not have the name checking model. Choose another in Settings.";
        list = list.push(text(message).size(12).style(text::danger));
    }
    if !look.session.checks_names {
        let why = if look.session.name_checking {
            "The squads were not ready at Start, so only your auto-corrections are used."
        } else {
            "Name checking is off, so only your auto-corrections are used."
        };
        list = list.push(text(why).size(12).style(style::muted));
    }
    let captions = look.session.snapshot.captions.iter().zip(&checks.list);
    let finished = captions.take_while(|(_, check)| **check != Check::Waiting);
    for (index, (caption, check)) in finished.enumerate().skip(look.visible.start) {
        let words = match checks.corrected(index) {
            Some(corrected) => look.words(&corrected.text, &corrected.names),
            None => look.words(&caption.text, &[]),
        };
        let content = match check {
            Check::Kept | Check::Waiting | Check::Corrected(_) => words,
            Check::NotConfirmed => look.not_confirmed(caption),
            Check::NotChecked => column![
                words,
                text("Not checked")
                    .size(look.size() as f32 * 0.75)
                    .style(look.quiet_style())
            ]
            .into(),
        };
        let place = (caption.start, caption.gap_before);
        list = look.push(list, index, place, content);
    }
    list
}

/// A place for every caption, so that late replies never push text around.
fn korean<'a>(
    look: &Look<'a>,
    translations: &'a Translations,
    mut list: Captions<'a>,
) -> Captions<'a> {
    if translations.model_missing {
        let message = format!("oMLX does not have the translation model {TRANSLATION_MODEL}.");
        list = list.push(text(message).size(12).style(text::danger));
    }
    let captions = look
        .session
        .snapshot
        .captions
        .iter()
        .zip(&translations.list);
    let captions = captions.enumerate().take(look.visible.end);
    for (index, (caption, translation)) in captions.skip(look.visible.start) {
        let content = match translation {
            Translation::Korean(korean) => look.words(&korean.text, &korean.names),
            // As high as one line of text.
            Translation::Waiting if look.is_simple() => look.quiet(" "),
            Translation::Waiting => look.quiet("Translating…"),
            Translation::Unavailable => look.quiet("Translation unavailable"),
            Translation::NotConfirmed => look.quiet("(not confirmed)"),
        };
        let place = (caption.start, caption.gap_before);
        list = look.push(list, index, place, content);
    }
    list
}

fn underlined<'a>(words: &'a str, changed: &[Range<usize>]) -> Vec<Span<'a>> {
    let mut spans = Vec::new();
    let mut from = 0;
    for name in changed {
        spans.push(span(&words[from..name.start]));
        spans.push(span(&words[name.clone()]).underline(true));
        from = name.end;
    }
    spans.push(span(&words[from..]));
    spans
}

/// Each kind has lines of its own, so that nothing depends on color alone: one thick line for
/// home, two thin ones for away and one thin one for the rest. A changed name has one more.
fn colored<'a>(
    words: &'a str,
    marks: &[Mark],
    changed: &[Range<usize>],
    vivid: &Vivid,
    size: u32,
) -> Vec<Span<'a>> {
    let overlap = |a: &Range<usize>, b: &Range<usize>| a.start < b.end && b.start < a.end;
    let mut parts: Vec<(&Range<usize>, Option<Kind>, bool)> = marks
        .iter()
        .map(|mark| {
            let is_changed = changed.iter().any(|name| overlap(name, &mark.at));
            (&mark.at, Some(mark.kind), is_changed)
        })
        .collect();
    let unmarked = changed
        .iter()
        .filter(|name| !marks.iter().any(|mark| overlap(name, &mark.at)));
    parts.extend(unmarked.map(|name| (name, None, true)));
    parts.sort_by_key(|(at, ..)| at.start);
    let mut spans = Vec::new();
    let mut from = 0;
    for (at, kind, is_changed) in parts {
        spans.push(span(&words[from..at.start]));
        let part = span(&words[at.clone()]);
        spans.push(match kind {
            Some(Kind::Home) => {
                let line = Background::Color(vivid.home);
                lined(part.color(vivid.home).underline(is_changed), line, size)
            }
            Some(Kind::Away) => {
                let lines = two_lines(vivid.away);
                lined(part.color(vivid.away).underline(is_changed), lines, size)
            }
            Some(Kind::Moment) => part.color(vivid.moment).underline(true),
            Some(Kind::Shared) | None => part.underline(true),
        });
        from = at.end;
    }
    spans.push(span(&words[from..]));
    spans
}

/// Iced draws one thin line under a span. The highlight of the span, moved below that line, draws
/// the others.
fn lined(part: Span<'_>, lines: Background, size: u32) -> Span<'_> {
    let height = (size / 14 * 3) as f32;
    let size = size as f32;
    // Iced's own line is at 1.17 of the text size.
    let top = (size * 1.17).ceil() + 3.0;
    part.background(lines).padding(Padding {
        top: -top,
        bottom: top + height - size * VIVID_LINE_HEIGHT,
        ..Padding::ZERO
    })
}

/// A line, a space and a line of the same height.
fn two_lines(color: Color) -> Background {
    let none = color.scale_alpha(0.0);
    let stops = [
        (0.0, color),
        (0.33, color),
        (0.34, none),
        (0.66, none),
        (0.67, color),
        (1.0, color),
    ];
    let lines = stops
        .into_iter()
        .fold(Linear::new(0.0), |lines, (at, color)| {
            lines.add_stop(at, color)
        });
    Background::Gradient(lines.into())
}

/// Joins the letters of each word, also where a span ends within one.
fn join_words(spans: &mut [Span<'_>]) {
    let mut last = ' ';
    for span in spans {
        let joined = unbroken_words(&span.text, last);
        last = span.text.chars().last().unwrap_or(last);
        span.text = joined.into();
    }
}

/// Joins the letters of each word, because Unicode lets a line break between Hangul syllables.
/// `last` is the letter before the text.
fn unbroken_words(korean: &str, mut last: char) -> String {
    const WORD_JOINER: char = '\u{2060}';
    let mut joined = String::with_capacity(korean.len() * 2);
    for letter in korean.chars() {
        if !letter.is_whitespace() && !last.is_whitespace() {
            joined.push(WORD_JOINER);
        }
        joined.push(letter);
        last = letter;
    }
    joined
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn colored_parts_keep_the_whole_text() {
        let words = "Saka beats Munoz to the goal, says Bob";
        let at = |part: &str| {
            let start = words.find(part).unwrap();
            start..start + part.len()
        };
        let marks = [
            (at("Saka"), Kind::Home),
            (at("Munoz"), Kind::Away),
            (at("goal"), Kind::Moment),
        ]
        .map(|(at, kind)| Mark { at, kind });
        let vivid = style::vivid(iced::theme::Mode::Light, [None; 2]);
        // Bob was corrected, but is not in these squads.
        let changed = [at("Munoz"), at("Bob")];
        let spans = colored(words, &marks, &changed, &vivid, 18);
        let text: String = spans.iter().map(|span| &*span.text).collect();
        assert_eq!(text, words);
        let look = |part: &str| {
            let span = spans.iter().find(|span| span.text == part).unwrap();
            (span.color, span.underline, span.highlight.is_some())
        };
        assert_eq!(look("Saka"), (Some(vivid.home), false, true));
        assert_eq!(look("Munoz"), (Some(vivid.away), true, true));
        assert_eq!(look("goal"), (Some(vivid.moment), true, false));
        assert_eq!(look("Bob"), (None, true, false));
    }

    #[test]
    fn korean_words_stay_joined_where_a_color_ends() {
        let mut spans = vec![span("사카"), span("가 골")];
        join_words(&mut spans);
        assert_eq!(spans[0].text, "사\u{2060}카");
        assert_eq!(spans[1].text, "\u{2060}가 골");
    }

    #[test]
    fn korean_words_are_joined_but_not_the_spaces() {
        assert_eq!(
            super::unbroken_words("공을 잡아", ' '),
            "공\u{2060}을 잡\u{2060}아"
        );
    }
}
