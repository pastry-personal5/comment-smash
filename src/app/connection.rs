//! Which address and key the app uses for oMLX.

use std::fmt;
use std::io;
use std::sync::{Arc, Mutex, PoisonError};

use super::settings::Address;
use super::status::ModelService;

/// A key that can be sent in a header. It never appears in debug output.
#[derive(Clone, PartialEq, Eq)]
pub struct Key(String);

impl Key {
    /// `None` if it is empty or holds something a header cannot.
    pub fn new(text: &str) -> Option<Self> {
        let text = text.trim();
        let fits = !text.is_empty() && text.bytes().all(|byte| (b' '..=b'~').contains(&byte));
        fits.then(|| Self(text.to_owned()))
    }

    pub fn reveal(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for Key {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Key")
    }
}

pub trait KeyStore: Send + Sync {
    /// `None` if there is no saved key, or it cannot be read.
    fn load(&self) -> Option<Key>;

    fn save(&self, key: &Key) -> io::Result<()>;

    fn remove(&self) -> io::Result<()>;
}

/// Where the key in use comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeySource {
    App,
    Config,
    Missing,
}

pub struct Connection {
    pub service: Arc<dyn ModelService>,
    store: Arc<dyn KeyStore>,
    config: Option<Key>,
    /// The key typed in the app, even if saving it failed.
    typed: Mutex<Option<Key>>,
    writing: Mutex<()>,
}

impl Connection {
    pub fn new(
        service: Arc<dyn ModelService>,
        store: Arc<dyn KeyStore>,
        config: Option<Key>,
    ) -> Self {
        Self {
            typed: Mutex::new(store.load()),
            service,
            store,
            config,
            writing: Mutex::default(),
        }
    }

    pub fn key_source(&self) -> KeySource {
        if self.typed().is_some() {
            KeySource::App
        } else if self.config.is_some() {
            KeySource::Config
        } else {
            KeySource::Missing
        }
    }

    /// Uses this address from the next request on, with the key in use.
    pub fn connect(&self, address: Address) {
        let key = self.typed().or_else(|| self.config.clone());
        self.service.connect(address, key.as_ref());
    }

    /// Takes effect at the next `connect`. `None` goes back to the config key.
    pub fn set_key(&self, key: Option<Key>) {
        *self.typed.lock().unwrap_or_else(PoisonError::into_inner) = key;
    }

    /// Writes or removes the key file to match the newest `set_key`.
    pub fn save_key(&self) -> io::Result<()> {
        let _writing = self.writing.lock().unwrap_or_else(PoisonError::into_inner);
        let result = match self.typed() {
            Some(key) => self.store.save(&key),
            None => self.store.remove(),
        };
        if let Err(error) = &result {
            tracing::error!(kind = ?error.kind(), "oMLX key file not changed");
        }
        result
    }

    fn typed(&self) -> Option<Key> {
        self.typed
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }
}

#[cfg(test)]
pub mod tests {
    use super::*;

    #[derive(Default)]
    pub struct Memory(pub Mutex<Option<Key>>);

    impl KeyStore for Memory {
        fn load(&self) -> Option<Key> {
            self.0.lock().unwrap().clone()
        }

        fn save(&self, key: &Key) -> io::Result<()> {
            *self.0.lock().unwrap() = Some(key.clone());
            Ok(())
        }

        fn remove(&self) -> io::Result<()> {
            *self.0.lock().unwrap() = None;
            Ok(())
        }
    }

    #[test]
    fn keys_must_fit_a_header_and_stay_out_of_debug_output() {
        assert_eq!(Key::new(" a-1 \n").unwrap().reveal(), "a-1");
        for bad in ["", "  ", "a\nb", "키"] {
            assert_eq!(Key::new(bad), None);
        }
        assert!(!format!("{:?}", Key::new("secret")).contains("secret"));
    }

    #[test]
    fn the_config_key_is_used_until_one_is_typed() {
        let store = Arc::new(Memory::default());
        let service = Arc::new(crate::app::status::tests::Silent);
        let connection = Connection::new(service.clone(), store.clone(), Key::new("config"));
        assert_eq!(connection.key_source(), KeySource::Config);
        connection.set_key(Key::new("typed"));
        connection.save_key().unwrap();
        assert_eq!(connection.key_source(), KeySource::App);
        assert_eq!(store.load(), Key::new("typed"));
        connection.set_key(None);
        connection.save_key().unwrap();
        assert_eq!(connection.key_source(), KeySource::Config);
        assert_eq!(store.load(), None);
        let without = Connection::new(service, store, None);
        assert_eq!(without.key_source(), KeySource::Missing);
    }
}
