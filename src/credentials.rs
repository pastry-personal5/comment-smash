use alt_ai::{CredentialError, CredentialRef, CredentialResolver, Secret};
use serde::Deserialize;
use std::{fs, future::Future, pin::Pin};

pub const CREDENTIAL_ID: &str = "omlx-inference";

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

    pub fn api_key(&self) -> &str {
        &self.0
    }
}

impl CredentialResolver for KeyResolver {
    fn resolve<'a>(
        &'a self,
        reference: &'a CredentialRef,
    ) -> Pin<Box<dyn Future<Output = Result<Secret, CredentialError>> + Send + 'a>> {
        Box::pin(async {
            if reference.0 == CREDENTIAL_ID {
                Ok(Secret::new(self.api_key().to_owned()))
            } else {
                Err(CredentialError)
            }
        })
    }
}
