//! Keeps the viewer's auto-correction entries of every team.

use std::collections::BTreeMap;
use std::io;
use std::sync::Arc;

use super::match_list::Choice;
use crate::domain::corrections::{Entries, List, Refusal, Rules};

/// The entries by the name of the team.
pub type Teams = BTreeMap<String, Entries>;

/// The file is there, but cannot be used.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Unreadable;

pub trait CorrectionStore: Send + Sync {
    /// Empty if nothing was saved yet.
    fn load(&self) -> Result<Teams, Unreadable>;

    fn save(&self, teams: &Teams) -> io::Result<()>;
}

/// Why the entries are not safe.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Trouble {
    /// Nothing can change, so that the file is never overwritten.
    Unreadable,
    NotSaved,
}

pub struct Corrections {
    store: Arc<dyn CorrectionStore>,
    teams: Teams,
    pub trouble: Option<Trouble>,
}

impl Corrections {
    pub fn load(store: Arc<dyn CorrectionStore>) -> Self {
        let loaded = store.load();
        let trouble = loaded.is_err().then_some(Trouble::Unreadable);
        let teams = loaded.unwrap_or_default();
        let entries = teams.values().map(|e| e.english.len() + e.korean.len());
        tracing::info!(entries = entries.sum::<usize>(), "auto-correction loaded");
        Self {
            store,
            teams,
            trouble,
        }
    }

    pub fn of(&self, team: &str) -> Entries {
        self.teams.get(team).cloned().unwrap_or_default()
    }

    pub fn can_change(&self) -> bool {
        self.trouble != Some(Trouble::Unreadable)
    }

    pub fn add(
        &mut self,
        team: &str,
        list: List,
        heard: &str,
        written: &str,
    ) -> Result<(), Refusal> {
        self.put(team, list, None, [heard, written])
    }

    /// Changes the entry for the words `old`, or adds one.
    pub fn put(
        &mut self,
        team: &str,
        list: List,
        old: Option<&str>,
        [heard, written]: [&str; 2],
    ) -> Result<(), Refusal> {
        if self.can_change() {
            let before = self.of(team);
            let mut entries = before.clone();
            let index = entries
                .list(list)
                .iter()
                .position(|e| Some(&*e.heard) == old);
            entries.put(list, index, heard, written)?;
            if entries != before {
                self.set(team, entries);
            }
        }
        Ok(())
    }

    pub fn delete(&mut self, team: &str, list: List, index: usize) {
        let mut entries = self.of(team);
        if self.can_change() && index < entries.list(list).len() {
            entries.list_mut(list).remove(index);
            self.set(team, entries);
        }
    }

    fn set(&mut self, team: &str, entries: Entries) {
        if entries == Entries::default() {
            self.teams.remove(team);
        } else {
            self.teams.insert(team.to_owned(), entries);
        }
        let saved = self.store.save(&self.teams);
        if let Err(error) = &saved {
            tracing::warn!(kind = ?error.kind(), "auto-correction not saved");
        }
        self.trouble = saved.is_err().then_some(Trouble::NotSaved);
    }

    /// What a session with these clubs uses. Nothing without a match.
    pub fn rules(&self, choice: Option<&Choice>) -> Rules {
        choice.map_or_else(Rules::default, |choice| {
            Rules::new(&self.of(choice.home.name()), &self.of(choice.away.name()))
        })
    }
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use std::sync::Mutex;

    /// `None` stands for a damaged file.
    pub struct Memory(pub Mutex<Option<Teams>>);

    impl Default for Memory {
        fn default() -> Self {
            Self(Mutex::new(Some(Teams::new())))
        }
    }

    impl CorrectionStore for Memory {
        fn load(&self) -> Result<Teams, Unreadable> {
            self.0.lock().unwrap().clone().ok_or(Unreadable)
        }

        fn save(&self, teams: &Teams) -> io::Result<()> {
            if teams.contains_key("unsaved") {
                return Err(io::ErrorKind::StorageFull.into());
            }
            *self.0.lock().unwrap() = Some(teams.clone());
            Ok(())
        }
    }

    #[test]
    fn each_change_is_saved_at_once() {
        let store = Arc::new(Memory::default());
        let mut all = Corrections::load(store.clone());
        all.add("Arsenal", List::English, "Sacker", "Saka").unwrap();
        all.add("Everton", List::Korean, "Ndiaye", "은디아예")
            .unwrap();
        let again = Corrections::load(store.clone());
        assert_eq!(again.of("Arsenal"), all.of("Arsenal"));
        assert_eq!(again.of("Everton").korean.len(), 1);
        let twice = all.add("Arsenal", List::English, "Sacker", "Sako");
        assert_eq!(twice, Err(Refusal::Duplicate));
        all.delete("Arsenal", List::English, 5);
        all.delete("Arsenal", List::English, 0);
        assert_eq!(store.load().unwrap().len(), 1);
        assert_eq!(all.trouble, None);
        all.add("unsaved", List::English, "a", "b").unwrap();
        assert_eq!(all.trouble, Some(Trouble::NotSaved));
        all.delete("unsaved", List::English, 0);
        assert_eq!(all.trouble, None);
    }

    #[test]
    fn a_damaged_file_is_never_overwritten() {
        let store = Arc::new(Memory(Mutex::new(None)));
        let mut all = Corrections::load(store.clone());
        all.add("Arsenal", List::English, "Sacker", "Saka").unwrap();
        all.delete("Arsenal", List::English, 0);
        assert_eq!(all.trouble, Some(Trouble::Unreadable));
        assert!(all.of("Arsenal").english.is_empty());
        assert!(store.0.lock().unwrap().is_none());
    }
}
