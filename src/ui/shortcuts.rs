//! Every keyboard shortcut. The window handles them and Settings lists them from the same table.

use iced::keyboard::{Key, Modifiers, key::Named};

use super::Screen;
use super::workspace::Panel;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Action {
    StartOrStop,
    Show(Screen),
    OpenSettings,
    Toggle(Panel),
    LargerCaptions,
    SmallerCaptions,
    ClosePanel,
    Minimize,
    NextMatch,
    PreviousMatch,
    Escape,
}

#[derive(Debug, Clone, Copy)]
enum Press {
    Command(&'static str),
    OptionCommand(&'static str),
    Plain(Named),
}

pub struct Shortcut {
    pub shown: &'static str,
    pub about: &'static str,
    /// Empty if macOS handles it.
    keys: &'static [(Press, Action)],
}

const fn shortcut(
    shown: &'static str,
    about: &'static str,
    keys: &'static [(Press, Action)],
) -> Shortcut {
    Shortcut { shown, about, keys }
}

use Press::{Command, OptionCommand, Plain};

pub const ALL: [Shortcut; 11] = [
    shortcut(
        "⌘R",
        "Start or Stop",
        &[(Command("r"), Action::StartOrStop)],
    ),
    shortcut(
        "⌘1, ⌘2, ⌘3",
        "Open Transcribe, Status, Recordings",
        &[
            (Command("1"), Action::Show(Screen::Transcribe)),
            (Command("2"), Action::Show(Screen::Status)),
            (Command("3"), Action::Show(Screen::Recordings)),
        ],
    ),
    shortcut(
        "⌥⌘1, ⌥⌘2, ⌥⌘3, ⌥⌘4",
        "Show or hide English, Corrected English, Korean, Info",
        &[
            (OptionCommand("1"), Action::Toggle(Panel::English)),
            (OptionCommand("2"), Action::Toggle(Panel::Corrected)),
            (OptionCommand("3"), Action::Toggle(Panel::Korean)),
            (OptionCommand("4"), Action::Toggle(Panel::Info)),
        ],
    ),
    shortcut(
        "⌘+, ⌘−",
        "Larger or smaller captions",
        &[
            (Command("+"), Action::LargerCaptions),
            (Command("="), Action::LargerCaptions),
            (Command("-"), Action::SmallerCaptions),
        ],
    ),
    shortcut(
        "⌘,",
        "Open Settings",
        &[(Command(","), Action::OpenSettings)],
    ),
    shortcut(
        "⌘W",
        "Close the active floating panel",
        &[(Command("w"), Action::ClosePanel)],
    ),
    shortcut(
        "⌘M",
        "Minimize the active window",
        &[(Command("m"), Action::Minimize)],
    ),
    shortcut("⌘Q", "Quit, asking first during a session", &[]),
    shortcut(
        "↑",
        "Choose the match above in Match setup",
        &[(Plain(Named::ArrowUp), Action::PreviousMatch)],
    ),
    shortcut(
        "↓",
        "Choose the match below in Match setup",
        &[(Plain(Named::ArrowDown), Action::NextMatch)],
    ),
    shortcut(
        "Esc",
        "Close a message, dialog or menu, or cancel a drag",
        &[(Plain(Named::Escape), Action::Escape)],
    ),
];

impl Press {
    fn matches(self, key: &Key, modifiers: Modifiers) -> bool {
        let is_character = |wanted| matches!(key, Key::Character(typed) if typed == wanted);
        match self {
            Self::Command(wanted) => {
                is_character(wanted) && modifiers.command() && !modifiers.alt()
            }
            Self::OptionCommand(wanted) => {
                is_character(wanted) && modifiers.command() && modifiers.alt()
            }
            Self::Plain(named) => *key == Key::Named(named) && modifiers.is_empty(),
        }
    }
}

pub fn action(key: &Key, modifiers: Modifiers) -> Option<Action> {
    let mut keys = ALL.iter().flat_map(|shortcut| shortcut.keys);
    keys.find(|(press, _)| press.matches(key, modifiers))
        .map(|(_, action)| *action)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_shortcut_does_only_what_the_page_says() {
        for (press, expected) in ALL.iter().flat_map(|shortcut| shortcut.keys) {
            let (key, modifiers) = match *press {
                Command(key) => (Key::Character(key.into()), Modifiers::COMMAND),
                OptionCommand(key) => (
                    Key::Character(key.into()),
                    Modifiers::COMMAND | Modifiers::ALT,
                ),
                Plain(key) => (Key::Named(key), Modifiers::empty()),
            };
            assert_eq!(action(&key, modifiers), Some(*expected));
            let other = modifiers ^ Modifiers::COMMAND;
            assert_eq!(action(&key, other), None);
        }
        // The app handles these, and macOS handles ⌘Q, so the page lists every one.
        let shown: Vec<_> = ALL.iter().map(|shortcut| shortcut.shown).collect();
        for keys in ["⌘R", "⌘W", "⌘M", "⌘Q", "⌘,", "↑", "↓", "Esc"] {
            assert!(shown.contains(&keys));
        }
        assert!(ALL.iter().all(|s| s.keys.is_empty() == (s.shown == "⌘Q")));
    }
}
