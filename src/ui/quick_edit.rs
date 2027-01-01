//! Quick Edit: the names of a squad, and beside them the auto-correction entries to fill in.

use std::collections::{HashMap, HashSet};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::time::Duration;

use iced::widget::operation::{focus, snap_to_end};
use iced::widget::{
    Id, Space, button, column, container, keyed_column, row, scrollable, text, text_input,
};
use iced::{Alignment, Element, Fill, Size, Task, clipboard, padding};
use objc2::runtime::{AnyObject, Bool};
use objc2::{class, msg_send, sel};

use super::settings::Typed;
use super::symbols::Symbol;
use super::{App, Dialog, Message, corrections, style};
use crate::app::corrections::Trouble;
use crate::domain::corrections::{Entries, List, Refusal, is_hangul};
use crate::domain::names::fold;
use crate::domain::roster::Person;

/// Both fit side by side in the smallest window.
const NAMES_SIZE: Size = Size::new(520.0, 652.0);
const EDITOR_SIZE: Size = Size::new(616.0, 652.0);
const GAP: f32 = 16.0;
const SAVE_AFTER: Duration = Duration::from_secs(1);
const COPIED_FOR: Duration = Duration::from_millis(1500);

/// One way to say a name.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Name {
    english: String,
    korean: Option<String>,
    /// More than one person of the team has it.
    is_shared: bool,
}

/// One entry, or room for one.
#[derive(Debug, Clone, Default)]
pub struct Row {
    /// Stays the same while rows come and go, so that the cursor stays in its cell.
    key: u64,
    /// The English name it is for. `None` if both sides can be typed.
    name: Option<String>,
    /// Before and After, as shown.
    cells: [Typed; 2],
    /// The words of its saved entry.
    saved: Option<String>,
    is_changed: bool,
    refusal: Option<Refusal>,
}

#[derive(Debug, Default)]
pub struct Quick {
    list: Option<List>,
    rows: Vec<Row>,
    /// Counts added rows, for their keys.
    added: u64,
    /// Counts changes, so that only the last pause saves.
    typed: u64,
    is_saved: bool,
    /// A refused cell held the dialogs open once.
    has_stopped: bool,
    copied: Option<(u64, Typed)>,
}

impl Row {
    fn can_type(&self, side: usize, list: List) -> bool {
        self.name.is_none() || side == list as usize
    }

    /// The words to look for, and what to write.
    fn entry(&self, list: List) -> [&str; 2] {
        let [before, after] = self.cells.each_ref().map(|cell| cell.0.trim());
        match &self.name {
            Some(name) if list == List::Korean => [name, after],
            _ => [before, after],
        }
    }
}

impl Quick {
    fn list(&self) -> List {
        self.list.unwrap_or(List::English)
    }

    pub fn is_changed(&self) -> bool {
        self.rows.iter().any(|row| row.is_changed)
    }

    /// The newest pause, for [`App::pause_quick`].
    pub fn pauses(&self) -> u64 {
        self.typed
    }

    /// Shows the newest names and entries, and keeps what is not saved.
    fn replace(&mut self, mut rows: Vec<Row>) {
        for old in std::mem::take(&mut self.rows) {
            let is_same = |row: &&mut Row| match &old.name {
                Some(_) => row.key == old.key,
                None => row.name.is_none() && row.saved.is_some() && row.saved == old.saved,
            };
            let is_open = old.is_changed || old.refusal.is_some();
            match rows.iter_mut().find(is_same) {
                Some(row) if is_open => *row = old,
                Some(row) => row.key = old.key,
                None if old.name.is_none() && old.saved.is_none() => rows.push(old),
                None => {}
            }
        }
        self.rows = rows;
    }
}

fn key_of(list: List, kind: &str, words: &str) -> u64 {
    let mut hasher = DefaultHasher::new();
    (list as usize, kind, words).hash(&mut hasher);
    hasher.finish()
}

fn cell_id(key: u64, side: usize) -> Id {
    Id::from(format!("quick-{key}-{side}"))
}

/// The surname and then the full name of each person, by surname.
fn names(people: &[Person]) -> Vec<Name> {
    let mut people: Vec<_> = people.iter().collect();
    people.sort_by_cached_key(|person| (fold(&person.surname), fold(&person.name)));
    let mut names: Vec<Name> = Vec::new();
    let mut places = HashMap::new();
    for person in people {
        let korean = person.korean.as_ref();
        let surname = korean.and_then(|korean| korean.surname.clone());
        let full = (&person.name, korean.map(|korean| korean.full.clone()));
        let forms = [(&person.surname, surname), full];
        let skipped = usize::from(person.surname == person.name || person.surname.is_empty());
        for (english, korean) in forms.into_iter().skip(skipped) {
            if let Some(at) = places.get(english) {
                let name: &mut Name = &mut names[*at];
                name.is_shared = true;
                continue;
            }
            places.insert(english, names.len());
            names.push(Name {
                english: english.clone(),
                korean,
                is_shared: false,
            });
        }
    }
    names
}

fn rows(names: &[Name], entries: &Entries, list: List) -> Vec<Row> {
    let entries = entries.list(list);
    let mut used = HashSet::new();
    // A shared surname does not tell whose Korean name is meant.
    let names = names
        .iter()
        .filter(|name| list == List::English || !name.is_shared);
    let mut rows: Vec<_> = names
        .map(|name| {
            let mut mine = entries.iter().enumerate().filter(|(_, entry)| match list {
                List::English => entry.written == name.english,
                List::Korean => entry.is_for(&name.english),
            });
            let entry = mine.next().map(|(at, entry)| {
                used.insert(at);
                entry
            });
            let korean = name.korean.as_ref().unwrap_or(&name.english);
            let cells = match list {
                List::English => [entry.map(|entry| &entry.heard), Some(&name.english)],
                List::Korean => [Some(korean), entry.map(|entry| &entry.written)],
            };
            Row {
                key: key_of(list, "name", &name.english),
                name: Some(name.english.clone()),
                cells: cells.map(|cell| Typed(cell.cloned().unwrap_or_default())),
                saved: entry.map(|entry| entry.heard.clone()),
                ..Row::default()
            }
        })
        .collect();
    let others = entries.iter().enumerate();
    let others = others.filter(|(at, _)| !used.contains(at));
    rows.extend(others.map(|(_, entry)| Row {
        key: key_of(list, "entry", &entry.heard),
        cells: [&entry.heard, &entry.written].map(|words| Typed(words.clone())),
        saved: Some(entry.heard.clone()),
        ..Row::default()
    }));
    rows
}

/// Makes macOS forget the syllable it is building, after the app has kept it. Otherwise the
/// syllable would go on in the next field. Call on the main thread.
pub fn stop_composing() {
    // SAFETY: this runs on the main thread. The application, its key window and the view with
    // the focus live as long as the call, and the view is asked first if it has the method,
    // which takes and returns nothing. Messages to `nil` do nothing.
    unsafe {
        let app: *mut AnyObject = msg_send![class!(NSApplication), sharedApplication];
        let window: *mut AnyObject = msg_send![app, keyWindow];
        if window.is_null() {
            return;
        }
        let view: *mut AnyObject = msg_send![window, firstResponder];
        if view.is_null() {
            return;
        }
        let can_stop: Bool = msg_send![view, respondsToSelector: sel!(unmarkText)];
        if can_stop.as_bool() {
            let () = msg_send![view, unmarkText];
        }
    }
}

impl App {
    fn people(&self, side: usize) -> &[Person] {
        // The match can have changed since the dialogs opened.
        let choice = self.matches.choice.as_ref();
        let sides = choice.map(|choice| [&choice.home, &choice.away]);
        let is_same = sides.is_some_and(|sides| sides[side].name() == self.editing.teams[side]);
        let squad = is_same
            .then(|| self.rosters.squads[side].roster())
            .flatten();
        squad.map_or(&[], |roster| &roster.people)
    }

    /// The English name for a Korean one of the team shown, which is what an entry is saved by.
    pub fn saved_words(&self, list: List, words: &str) -> String {
        let words = words.split_whitespace().collect::<Vec<_>>().join(" ");
        if list == List::English || !is_hangul(&words) {
            return words;
        }
        let names = names(self.people(self.editing.side));
        let mut named = names
            .iter()
            .filter(|name| name.korean.as_ref() == Some(&words));
        match (named.next(), named.next()) {
            (Some(name), None) if !name.is_shared => name.english.clone(),
            _ => words,
        }
    }

    /// Call when names, the team or the list changed.
    pub fn refresh_quick(&mut self) {
        if self.dialogs.contains(&Dialog::Quick) {
            let list = self.quick.list();
            let names = names(self.people(self.editing.side));
            let entries = self.corrections.of(self.editing.team());
            self.quick.replace(rows(&names, &entries, list));
        }
    }

    /// Saves every changed row. Returns whether nothing was refused.
    pub fn save_quick(&mut self) -> bool {
        if !self.dialogs.contains(&Dialog::Quick) {
            return true;
        }
        let _ = self.keep_composed();
        for index in 0..self.quick.rows.len() {
            self.save_row(index);
        }
        self.update_quit_question();
        self.quick.rows.iter().all(|row| row.refusal.is_none())
    }

    fn save_row(&mut self, index: usize) {
        let list = self.quick.list();
        let team = self.editing.team().to_owned();
        let row = &self.quick.rows[index];
        if !row.is_changed || !self.corrections.can_change() {
            return;
        }
        let [heard, written] = row.entry(list);
        let saved = row.saved.clone();
        let is_filled = !heard.is_empty() && !written.is_empty();
        let (refusal, saved) = if is_filled {
            let heard = self.saved_words(list, heard);
            let words = [&*heard, written];
            match self.corrections.put(&team, list, saved.as_deref(), words) {
                Ok(()) => (None, Some(heard)),
                Err(refusal) => (Some(refusal), saved),
            }
        } else {
            let entries = self.corrections.of(&team);
            let mut entries = entries.list(list).iter();
            if let Some(at) = entries.position(|entry| Some(&entry.heard) == saved.as_ref()) {
                self.corrections.delete(&team, list, at);
            }
            (None, None)
        };
        // A row that is half filled has nothing to save yet.
        let did_save = refusal.is_none() && (is_filled || self.quick.rows[index].saved.is_some());
        let row = &mut self.quick.rows[index];
        row.is_changed = refusal.is_some();
        (row.refusal, row.saved) = (refusal, saved);
        self.quick.is_saved |= did_save;
    }

    /// Saves before the rows go away. A refused one holds them once, so that it is seen.
    fn leave_quick(&mut self) -> bool {
        let may_leave = self.save_quick() || self.quick.has_stopped;
        self.quick.has_stopped = !may_leave;
        may_leave
    }

    fn show_rows(&mut self, side: usize, list: List) {
        if side != self.editing.side {
            self.editing.drafts = Default::default();
        }
        self.editing.side = side;
        self.editing.refusal = None;
        self.quick = Quick {
            list: Some(list),
            ..Quick::default()
        };
        self.refresh_quick();
    }

    pub fn open_quick(&mut self) -> Task<Message> {
        if !self.add_typed_corrections() {
            return Task::none();
        }
        self.dialogs.push(Dialog::Quick);
        self.popup = None;
        self.show_rows(self.editing.side, List::English);
        Task::none()
    }

    /// Returns whether both dialogs may close.
    pub fn close_quick(&mut self) -> bool {
        let may_close = self.dialog() != Some(Dialog::Quick) || self.leave_quick();
        if may_close {
            self.quick = Quick::default();
        }
        may_close
    }

    pub fn show_quick(&mut self, side: usize, list: Option<List>) {
        if self.leave_quick() {
            self.show_rows(side, list.unwrap_or(self.quick.list()));
        }
    }

    pub fn type_quick(&mut self, key: u64, side: usize, typed: Typed) -> Task<Message> {
        let mut rows = self.quick.rows.iter_mut();
        let Some(row) = rows.find(|row| row.key == key) else {
            return Task::none();
        };
        row.cells[side] = typed;
        row.is_changed = true;
        row.refusal = None;
        self.save_later()
    }

    fn save_later(&mut self) -> Task<Message> {
        self.quick.is_saved = false;
        self.quick.has_stopped = false;
        self.quick.typed += 1;
        self.update_quit_question();
        let typed = self.quick.typed;
        Task::future(async move {
            tokio::time::sleep(SAVE_AFTER).await;
            Message::QuickPaused(typed)
        })
    }

    pub fn pause_quick(&mut self, typed: u64) {
        if typed != self.quick.typed {
            return;
        }
        // Korean input holds the last syllable until more is typed, but people see it in the cell.
        let composed = self.composed_cell();
        let before = composed.map(|(index, side)| {
            let cell = &mut self.quick.rows[index].cells[side].0;
            let before = cell.clone();
            cell.push_str(&self.editing.composing.0);
            before
        });
        for index in 0..self.quick.rows.len() {
            self.save_row(index);
        }
        if let (Some((index, side)), Some(before)) = (composed, before) {
            self.quick.rows[index].cells[side].0 = before;
        }
        self.update_quit_question();
    }

    /// The row and side where a syllable is being built.
    fn composed_cell(&self) -> Option<(usize, usize)> {
        let field = self.editing.composing_in.as_ref()?;
        let rows = self.quick.rows.iter().enumerate();
        let mut cells = rows.flat_map(|(index, row)| [(index, row, 0), (index, row, 1)]);
        let (index, _, side) = cells.find(|(_, row, side)| *field == cell_id(row.key, *side))?;
        Some((index, side))
    }

    /// Call when the syllable changed.
    pub fn compose_quick(&mut self) -> Task<Message> {
        let Some((index, _)) = self.composed_cell() else {
            return Task::none();
        };
        self.quick.rows[index].is_changed = true;
        self.save_later()
    }

    /// Saves on Return, and goes to the next cell.
    pub fn next_quick(&mut self, key: u64, side: usize) -> Task<Message> {
        self.save_quick();
        let list = self.quick.list();
        let cells = self.quick.rows.iter().flat_map(|row| {
            let sides = (0..2).filter(move |side| row.can_type(*side, list));
            sides.map(move |side| (row, side))
        });
        let mut cells = cells.skip_while(|(row, at)| (row.key, *at) != (key, side));
        match (cells.next(), cells.next()) {
            (Some((row, _)), Some((next, side))) if row.refusal.is_none() => {
                focus(cell_id(next.key, side))
            }
            _ => Task::none(),
        }
    }

    pub fn add_quick_row(&mut self) -> Task<Message> {
        self.quick.added += 1;
        let key = key_of(self.quick.list(), "added", &self.quick.added.to_string());
        self.quick.rows.push(Row {
            key,
            ..Row::default()
        });
        Task::batch([snap_to_end(rows_id()), focus(cell_id(key, 0))])
    }

    pub fn copy_name(&mut self, name: Typed) -> Task<Message> {
        let count = self.quick.copied.as_ref().map_or(0, |(count, _)| count + 1);
        self.quick.copied = Some((count, name.clone()));
        let later = Task::future(async move {
            tokio::time::sleep(COPIED_FOR).await;
            Message::CopyShown(count)
        });
        Task::batch([clipboard::write(name.0), later])
    }

    pub fn end_copy(&mut self, count: u64) {
        self.quick.copied.take_if(|(newest, _)| *newest == count);
    }

    /// Puts an unfinished syllable into the field it was typed in, as macOS apps do when a field
    /// loses the focus. A name that can only be read takes none.
    /// shortcut: it goes to the end of the text, read the cursor if people edit in the middle.
    pub fn keep_composed(&mut self) -> Task<Message> {
        let composed = self.composed_cell();
        let syllable = std::mem::take(&mut self.editing.composing).0;
        let field = self.editing.composing_in.take();
        if syllable.is_empty() {
            return Task::none();
        }
        if let Some((index, side)) = composed {
            let row = &self.quick.rows[index];
            let typed = Typed(row.cells[side].0.clone() + &syllable);
            return self.type_quick(row.key, side, typed);
        }
        for list in [List::English, List::Korean] {
            for side in 0..2 {
                if field == Some(corrections::field_id(list, side)) {
                    self.editing.drafts[list as usize][side].0 += &syllable;
                }
            }
        }
        Task::none()
    }
}

fn rows_id() -> Id {
    Id::new("quick-rows")
}

/// Both dialogs, which are one step: they open and close together.
pub fn view(app: &App) -> Element<'_, Message> {
    let dialog = |content, size: Size| {
        container(content)
            .padding(20)
            .width(size.width)
            .height(size.height)
            .style(style::dialog)
    };
    row![
        dialog(squad_names(app), NAMES_SIZE),
        dialog(editor(app), EDITOR_SIZE)
    ]
    .spacing(GAP)
    .into()
}

/// Why there are no names, if there are none.
fn missing_names<'a>(app: &App) -> Option<Element<'a, Message>> {
    let why = if !app.people(app.editing.side).is_empty() {
        return None;
    } else if app.rosters.is_loading {
        "Fetching the squad…"
    } else {
        "There is no squad for this team. You can still add rows."
    };
    Some(corrections::small(why).into())
}

fn squad_names(app: &App) -> Element<'_, Message> {
    let names = names(app.people(app.editing.side));
    let lines = names.into_iter().map(|name| {
        let key = key_of(List::English, "squad", &name.english);
        let korean = name.korean.map_or_else(
            || text("–").style(style::muted).width(Fill).into(),
            |korean| copied_name(app, korean),
        );
        let line = row![copied_name(app, name.english), korean].spacing(12);
        (key, line.align_y(Alignment::Center).into())
    });
    let heading = ["English", "Korean"].map(|name| corrections::small(name).width(Fill).into());
    column![
        text("Squad names").size(17).font(style::BOLD),
        text(app.editing.team()),
        row(heading).spacing(12).padding(padding::right(14)),
        missing_names(app),
        scrollable(keyed_column(lines).spacing(2).padding(padding::right(14)))
            .width(Fill)
            .height(Fill),
        corrections::small("Press the button to copy a name, or select a part and press ⌘C."),
    ]
    .spacing(12)
    .into()
}

fn copied_name(app: &App, name: String) -> Element<'_, Message> {
    let copied = app.quick.copied.as_ref();
    let symbol = match copied.is_some_and(|(_, copied)| copied.0 == name) {
        true => app.symbols.view(Symbol::Copied, 14.0, "✓"),
        false => app.symbols.view(Symbol::Copy, 14.0, "⧉"),
    };
    // Without a message for typing, Iced lets people select and copy but not change.
    let field = text_input("", &name)
        .style(style::read_only)
        .padding([4, 2]);
    let copy = button(symbol)
        .padding([4, 6])
        .style(style::choice(false))
        .on_press(Message::CopyName(Typed(name)));
    row![field, copy]
        .spacing(2)
        .align_y(Alignment::Center)
        .width(Fill)
        .into()
}

fn editor(app: &App) -> Element<'_, Message> {
    let (quick, editing) = (&app.quick, &app.editing);
    let list = quick.list();
    let tab = |name, is_on, message| {
        button(text(name))
            .style(style::outlined(is_on))
            .on_press(message)
            .into()
    };
    let teams = editing.teams.iter().enumerate().map(|(side, team)| {
        let message = Message::QuickShow(side, None);
        tab(team.as_str(), side == editing.side, message)
    });
    let lists = [("English", List::English), ("Korean", List::Korean)].map(|(name, shown)| {
        let message = Message::QuickShow(editing.side, Some(shown));
        tab(name, shown == list, message)
    });
    let about = match list {
        List::English => "Fill in Before with what was heard, and After is shown in its place.",
        List::Korean => {
            "Fill in After. Names tell the translation which spelling to use. Other Korean words are replaced."
        }
    };
    let other = app.corrections.of(&editing.teams[1 - editing.side]);
    let entries = app.corrections.of(editing.team());
    let other_names: HashSet<String> = match list {
        List::English => HashSet::new(),
        List::Korean => names(app.people(1 - editing.side))
            .into_iter()
            .map(|name| name.english)
            .collect(),
    };
    let lines = quick.rows.iter().map(|row| {
        let mut saved = entries.list(list).iter();
        let saved = saved.find(|entry| Some(&entry.heard) == row.saved.as_ref());
        let [home, away] = &editing.teams;
        let other_team = [away, home][editing.side];
        let note = if let Some(refusal) = row.refusal {
            Some(corrections::refused(refusal))
        } else if saved.is_some_and(|entry| other.disagree(list, entry)) {
            Some(corrections::conflict(other_team, home))
        } else if row
            .name
            .as_ref()
            .is_some_and(|name| other_names.contains(name))
        {
            let note = format!("{other_team} has this name too, and it changes as well.");
            Some(corrections::small(note))
        } else {
            None
        };
        (row.key, line(app, row, list, note.map(Into::into)))
    });
    let state = match app.corrections.trouble {
        Some(trouble) => corrections::trouble(trouble),
        None if quick.is_saved => corrections::small("Saved"),
        None => corrections::small("Saved automatically."),
    };
    let can_change = app.corrections.trouble != Some(Trouble::Unreadable);
    let heading = ["Before", "After"].map(|name| corrections::small(name).width(Fill).into());
    column![
        text("Quick Edit auto-correction")
            .size(17)
            .font(style::BOLD),
        row(teams).spacing(8),
        row(lists).spacing(8),
        corrections::small(about),
        row(heading).spacing(30).padding(padding::right(14)),
        missing_names(app),
        scrollable(keyed_column(lines).spacing(6).padding(padding::right(14)))
            .id(rows_id())
            .width(Fill)
            .height(Fill),
        button("+ Add row")
            .style(style::outlined(false))
            .on_press_maybe(can_change.then_some(Message::QuickAdd)),
        row![
            container(state.size(12)).width(Fill),
            Space::new(),
            button("Done").on_press(Message::CloseDialog)
        ]
        .spacing(12)
        .align_y(Alignment::Center),
    ]
    .spacing(10)
    .into()
}

fn line<'a>(
    app: &App,
    row: &'a Row,
    list: List,
    note: Option<Element<'a, Message>>,
) -> Element<'a, Message> {
    let can_change = app.corrections.can_change();
    let cell = |side: usize| {
        let field = text_input("", &row.cells[side].0).padding(4);
        if !can_change || !row.can_type(side, list) {
            return field.style(style::read_only);
        }
        let key = row.key;
        field
            .id(cell_id(key, side))
            .on_input(move |typed| Message::QuickTyped(key, side, Typed(typed)))
            .on_submit(Message::QuickNext(key, side))
    };
    let cells = row![cell(0), text("→"), cell(1)]
        .spacing(8)
        .align_y(Alignment::Center);
    column![cells, note].spacing(2).into()
}

#[cfg(test)]
impl Quick {
    /// The row that shows this name, or the last one without a name.
    pub fn key_of(&self, name: &str) -> u64 {
        let is_it = |row: &&Row| match name {
            "" => row.name.is_none(),
            name => row.name.is_some() && row.cells.iter().any(|cell| cell.0 == name),
        };
        self.rows.iter().rev().find(is_it).unwrap().key
    }

    pub fn cell(&self, name: &str, side: usize) -> Id {
        cell_id(self.key_of(name), side)
    }

    pub fn names(&self) -> Vec<&str> {
        self.rows.iter().map(|row| &*row.cells[0].0).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::corrections::tests::entries;
    use crate::domain::roster::tests::person;

    /// Each row as it is shown. A name that can only be read has no brackets.
    fn shown(rows: &[Row], list: List) -> Vec<String> {
        let cell = |row: &Row, side: usize| match row.can_type(side, list) {
            true => format!("[{}]", row.cells[side].0),
            false => row.cells[side].0.clone(),
        };
        let rows = rows.iter();
        rows.map(|row| format!("{} > {}", cell(row, 0), cell(row, 1)))
            .collect()
    }

    fn squad() -> Vec<Person> {
        vec![
            person("Virgil van Dijk", "NED", "버질 판 데이크"),
            person("Bukayo Saka", "ENG", "부카요 사카"),
            person("Ben White", "ENG", "벤 화이트"),
            person("Joe White", "ENG", "조 화이트"),
            person("Murillo", "BRA", "무릴루"),
            person("Harry Burn", "ENG", ""),
        ]
    }

    #[test]
    fn rows_hold_every_name_by_surname_and_every_entry() {
        let names = names(&squad());
        let saved = entries(
            &[("Sacker", "Saka"), ("Saker", "Saka"), ("gaffer", "manager")],
            &[("Saka", "싸카"), ("감독", "코치"), ("White", "와이트")],
        );
        let english = [
            "[] > Burn",
            "[] > Harry Burn",
            "[] > Murillo",
            "[Sacker] > Saka",
            "[] > Bukayo Saka",
            "[] > van Dijk",
            "[] > Virgil van Dijk",
            "[] > White",
            "[] > Ben White",
            "[] > Joe White",
            "[Saker] > [Saka]",
            "[gaffer] > [manager]",
        ];
        let rows_of = |list| rows(&names, &saved, list);
        assert_eq!(shown(&rows_of(List::English), List::English), english);
        let korean = [
            "Burn > []",
            "Harry Burn > []",
            "무릴루 > []",
            "사카 > [싸카]",
            "부카요 사카 > []",
            "판 데이크 > []",
            "버질 판 데이크 > []",
            "벤 화이트 > []",
            "조 화이트 > []",
            "[감독] > [코치]",
            "[White] > [와이트]",
        ];
        assert_eq!(shown(&rows_of(List::Korean), List::Korean), korean);
        let keys: HashSet<_> = rows_of(List::Korean).iter().map(|row| row.key).collect();
        assert_eq!(keys.len(), korean.len());
    }

    #[test]
    fn names_that_load_late_keep_what_is_being_typed() {
        let mut quick = Quick {
            list: Some(List::English),
            rows: rows(&[], &entries(&[("Sacker", "Saka")], &[]), List::English),
            ..Quick::default()
        };
        quick.rows.push(Row {
            key: 7,
            cells: [Typed("Bern".into()), Typed::default()],
            is_changed: true,
            ..Row::default()
        });
        let saved = entries(&[("Sacker", "Saka")], &[]);
        let squad = [person("Bukayo Saka", "ENG", "")];
        quick.replace(rows(&names(&squad), &saved, List::English));
        let expected = ["[Sacker] > Saka", "[] > Bukayo Saka", "[Bern] > []"];
        assert_eq!(shown(&quick.rows, List::English), expected);
        assert_eq!(quick.rows[2].key, 7);
    }
}
