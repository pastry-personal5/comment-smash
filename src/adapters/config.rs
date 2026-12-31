//! Reads `config/global_config.yaml`, which holds keys and stays out of version control.

use std::fs;

use serde::Deserialize;

use crate::app::connection::Key;

const PATH: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/config/global_config.yaml");

#[derive(Default)]
pub struct Config {
    pub omlx_key: Option<Key>,
    /// Adds per-window detail to the logs.
    pub debug_logs: bool,
}

#[derive(Deserialize)]
struct File {
    config: Sections,
}

#[derive(Deserialize)]
#[serde(default)]
#[derive(Default)]
struct Sections {
    // A section can be there without anything in it.
    ai_backend: Option<AiBackend>,
    logging: Option<Logging>,
}

#[derive(Default, Deserialize)]
#[serde(default)]
struct AiBackend {
    omlx: Option<Omlx>,
}

#[derive(Default, Deserialize)]
#[serde(default)]
struct Omlx {
    api_key: Option<String>,
}

#[derive(Default, Deserialize)]
#[serde(default)]
struct Logging {
    debug: bool,
}

/// `None` if the file is missing or unreadable. The reason is not given, because a parser's
/// message can quote the file.
pub fn load() -> Option<Config> {
    parse(&fs::read_to_string(PATH).ok()?)
}

fn parse(yaml: &str) -> Option<Config> {
    let File { config } = serde_saphyr::from_str(yaml).ok()?;
    Some(Config {
        omlx_key: config
            .ai_backend
            .and_then(|backend| backend.omlx)
            .and_then(|omlx| Key::new(&omlx.api_key?)),
        debug_logs: config.logging.is_some_and(|logging| logging.debug),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_its_own_settings_and_ignores_others() {
        let config = parse(
            "config:\n  other:\n    password: x\n  ai_backend:\n    omlx:\n      api_key: \"1234\"\n",
        )
        .unwrap();
        assert_eq!(config.omlx_key, Key::new("1234"));
        assert!(!config.debug_logs);
        let config = parse("config:\n  logging:\n    debug: true\n").unwrap();
        assert!(config.debug_logs && config.omlx_key.is_none());
        let empty = "config:\n  logging:\n  ai_backend:\n    omlx:\n      api_key: k\n";
        assert_eq!(parse(empty).unwrap().omlx_key, Key::new("k"));
        assert!(parse("config: [").is_none());
    }
}
