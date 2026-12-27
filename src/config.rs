use alt_ai::{CredentialError, CredentialRef, CredentialResolver, Secret};
use clap::ValueEnum;
use serde::{Deserialize, Serialize};
use std::{fs, future::Future, path::Path, pin::Pin};

pub const CREDENTIAL_ID: &str = "omlx-inference";
pub const PROMPT_MODEL: &str = "Qwen3-ASR-1.7B-bf16";

#[derive(Clone, Copy, ValueEnum)]
pub enum ContextPrompt {
    Teams,
    Roster,
}

#[derive(Deserialize)]
struct MatchContext {
    schema_version: u32,
    transcription_context: TranscriptionContext,
}

#[derive(Deserialize)]
struct TranscriptionContext {
    teams_only_prompt: String,
    compact_roster_prompt: String,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct RunConfig {
    pub schema_version: u32,
    pub model: String,
    pub language: Option<String>,
    #[serde(default = "default_chunk_seconds")]
    pub chunk_seconds: u32,
    #[serde(default)]
    decoder: Decoder,
}

#[derive(Default, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Decoder {
    temperature: Option<f64>,
    prompt: Option<String>,
    max_tokens: Option<u32>,
}

fn default_chunk_seconds() -> u32 {
    30
}

impl RunConfig {
    pub fn load(path: &Path) -> Result<Self, String> {
        let source = fs::read(path).map_err(|e| format!("cannot read run config: {e}"))?;
        Self::parse(&source)
    }

    fn parse(source: &[u8]) -> Result<Self, String> {
        let config: Self =
            serde_yaml::from_slice(source).map_err(|e| format!("invalid run config: {e}"))?;
        if config.schema_version != 1 {
            return Err("run config schema_version must be 1".into());
        }
        if config.model.trim().is_empty() || config.model.chars().any(char::is_control) {
            return Err(
                "run config model must contain a model ID without control characters".into(),
            );
        }
        if let Some(language) = &config.language
            && (language.is_empty()
                || !language
                    .bytes()
                    .all(|byte| byte.is_ascii_alphabetic() || byte == b'-'))
        {
            return Err("run config language must use ASCII letters and hyphens".into());
        }
        if config.chunk_seconds == 0 {
            return Err("run config chunk_seconds must be positive".into());
        }
        config.validate_prompt()?;
        for (name, set) in [
            ("temperature", config.decoder.temperature.is_some()),
            ("max_tokens", config.decoder.max_tokens.is_some()),
        ] {
            if set {
                return Err(format!(
                    "decoder.{name} is unsupported by the stock transcription stack; omit it or set it to null"
                ));
            }
        }
        Ok(config)
    }

    pub fn prompt(&self) -> Option<&str> {
        self.decoder.prompt.as_deref()
    }

    pub fn load_match_context(
        &mut self,
        path: &Path,
        variant: ContextPrompt,
    ) -> Result<(), String> {
        if self.prompt().is_some() {
            return Err("choose either decoder.prompt or --match-context".into());
        }
        let source = fs::read(path).map_err(|e| format!("cannot read match context: {e}"))?;
        let context: MatchContext = serde_yaml::from_slice(&source)
            .map_err(|e| format!("invalid match context YAML: {e}"))?;
        if context.schema_version != 1 {
            return Err("match context schema_version must be 1".into());
        }
        self.decoder.prompt = Some(match variant {
            ContextPrompt::Teams => context.transcription_context.teams_only_prompt,
            ContextPrompt::Roster => context.transcription_context.compact_roster_prompt,
        });
        self.validate_prompt()
    }

    fn validate_prompt(&self) -> Result<(), String> {
        if let Some(prompt) = self.prompt() {
            if prompt.trim().is_empty() {
                return Err("transcription prompt must contain text".into());
            }
            if self.model != PROMPT_MODEL {
                return Err(format!(
                    "transcription prompts require model {PROMPT_MODEL}"
                ));
            }
        }
        Ok(())
    }
}

#[derive(Deserialize)]
struct GlobalConfig {
    config: GlobalSettings,
}

#[derive(Deserialize)]
struct GlobalSettings {
    ai_backend: AiBackend,
}

#[derive(Deserialize)]
struct AiBackend {
    omlx: OmlxCredentials,
}

#[derive(Deserialize)]
struct OmlxCredentials {
    api_key: String,
}

pub struct KeyResolver(String);

impl KeyResolver {
    pub fn load() -> Result<Self, String> {
        let source = fs::read("config/global_config.yaml")
            .map_err(|e| format!("cannot read config/global_config.yaml: {e}"))?;
        let settings: GlobalConfig = serde_yaml::from_slice(&source).map_err(
            |_| "config/global_config.yaml must contain config.ai_backend.omlx.api_key as a string",
        )?;
        let key = settings.config.ai_backend.omlx.api_key;
        if key.trim().is_empty() {
            return Err("config.ai_backend.omlx.api_key is empty".into());
        }
        Ok(Self(key))
    }
}

impl CredentialResolver for KeyResolver {
    fn resolve<'a>(
        &'a self,
        reference: &'a CredentialRef,
    ) -> Pin<Box<dyn Future<Output = Result<Secret, CredentialError>> + Send + 'a>> {
        Box::pin(async {
            if reference.0 == CREDENTIAL_ID {
                Ok(Secret::new(self.0.clone()))
            } else {
                Err(CredentialError)
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_example_and_resolves_defaults() {
        assert!(RunConfig::parse(include_bytes!("../examples/transcription-config.yaml")).is_ok());
        let config = RunConfig::parse(b"schema_version: 1\nmodel: example\n").unwrap();
        assert_eq!(config.chunk_seconds, 30);
        assert!(config.language.is_none());
    }

    #[test]
    fn rejects_unknown_duplicate_and_unavailable_settings() {
        for extra in [
            "mystery: true\n",
            "model: duplicate\n",
            "language: null\nlanguage: en\n",
            "decoder: {temperature: 0}\n",
            "decoder: {prompt: roster}\n",
            "decoder: {max_tokens: 128}\n",
            "decoder: {temperature: null, temperature: null}\n",
            "chunk_seconds: 0\n",
            "---\nmodel: second\n",
        ] {
            let source = format!("schema_version: 1\nmodel: example\n{extra}");
            assert!(RunConfig::parse(source.as_bytes()).is_err(), "{extra}");
        }
    }

    #[test]
    fn accepts_nonblank_prompt_for_the_qualified_model() {
        let source = format!(
            "schema_version: 1\nmodel: {PROMPT_MODEL}\ndecoder: {{prompt: '  Emi Buendía  '}}\n"
        );
        let config = RunConfig::parse(source.as_bytes()).unwrap();
        assert_eq!(config.prompt(), Some("  Emi Buendía  "));
        assert!(RunConfig::parse(source.replace("Emi Buendía", "").as_bytes()).is_err());
    }
}
