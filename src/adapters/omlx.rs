//! Talks to the local oMLX service. Nothing here leaves the Mac.

use std::time::Duration;

use reqwest::header::{AUTHORIZATION, HeaderValue};
use reqwest::multipart::{Form, Part};
use reqwest::{Client, RequestBuilder, StatusCode, redirect};
use serde::Deserialize;

use super::pcm;
use crate::app::session::Pending;
use crate::app::status::{ModelService, ServiceStatus};
use crate::domain::audio::SAMPLE_RATE;
use crate::domain::session::Failure;
pub use crate::domain::status::RequestFailure as Error;

const ENDPOINT: &str = "http://127.0.0.1:8196";
/// Replies are short. A larger one is a mistake.
const LARGEST_REPLY: usize = 1 << 20;
const STATUS_DEADLINE: Duration = Duration::from_secs(3);
const CONNECT: Duration = Duration::from_secs(2);
/// Fast speech stays well below this. Longer replies are the model repeating itself.
const BYTES_PER_SECOND: usize = 40;

#[derive(Clone)]
pub struct Omlx {
    client: Client,
    endpoint: String,
    key: Option<HeaderValue>,
}

#[derive(Deserialize)]
struct Models {
    data: Vec<Model>,
}

#[derive(Deserialize)]
struct Model {
    id: String,
}

#[derive(Deserialize)]
struct Transcription {
    text: String,
}

impl Omlx {
    pub fn new(key: Option<&str>) -> Self {
        Self::at(ENDPOINT.into(), key)
    }

    pub fn at(endpoint: String, key: Option<&str>) -> Self {
        let client = Client::builder()
            .no_proxy()
            .redirect(redirect::Policy::none())
            .connect_timeout(CONNECT)
            .build()
            .expect("a client without TLS or proxies has nothing that can fail");
        let key = key.and_then(|key| {
            let mut value = HeaderValue::from_str(&format!("Bearer {key}")).ok()?;
            value.set_sensitive(true);
            Some(value)
        });
        Self {
            client,
            endpoint,
            key,
        }
    }

    pub async fn models(&self, deadline: Duration) -> Result<Vec<String>, Error> {
        let request = self.client.get(format!("{}/v1/models", self.endpoint));
        let models: Models = self.send(request, deadline).await?;
        Ok(models.data.into_iter().map(|model| model.id).collect())
    }

    pub async fn transcribe(
        &self,
        model: &str,
        samples: &[i16],
        deadline: Duration,
    ) -> Result<String, Error> {
        let audio = Part::bytes(pcm::wav(samples))
            .file_name("audio.wav")
            .mime_str("audio/wav")
            .map_err(|_| Error::Unusable)?;
        let form = Form::new()
            .text("model", model.to_owned())
            .text("language", "en")
            .part("file", audio);
        let url = format!("{}/v1/audio/transcriptions", self.endpoint);
        let request = self.client.post(url).multipart(form);
        let reply: Transcription = self.send(request, deadline).await?;
        let most = 60 + BYTES_PER_SECOND * samples.len() / SAMPLE_RATE as usize;
        if reply.text.len() > most {
            return Err(Error::Suppressed);
        }
        Ok(reply.text)
    }

    async fn send<T: serde::de::DeserializeOwned>(
        &self,
        request: RequestBuilder,
        deadline: Duration,
    ) -> Result<T, Error> {
        let key = self.key.clone().ok_or(Error::KeyRefused)?;
        let mut reply = request
            .header(AUTHORIZATION, key)
            .timeout(deadline)
            .send()
            .await
            .map_err(category)?;
        match reply.status() {
            StatusCode::OK => {}
            StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN => return Err(Error::KeyRefused),
            StatusCode::NOT_FOUND => return Err(Error::ModelMissing),
            _ => return Err(Error::Unusable),
        }
        let mut body = Vec::new();
        while let Some(chunk) = reply.chunk().await.map_err(category)? {
            body.extend_from_slice(&chunk);
            if body.len() > LARGEST_REPLY {
                return Err(Error::Suppressed);
            }
        }
        serde_json::from_slice(&body).map_err(|_| Error::Unusable)
    }
}

#[derive(Deserialize)]
struct ServerStatus {
    version: String,
    models_loaded: u32,
    model_memory_used: u64,
    model_memory_max: Option<u64>,
}

impl ModelService for Omlx {
    fn status(&self) -> Pending<Result<ServiceStatus, Failure>> {
        let omlx = self.clone();
        Box::pin(async move {
            let request = omlx.client.get(format!("{}/api/status", omlx.endpoint));
            let status: ServerStatus =
                omlx.send(request, STATUS_DEADLINE).await.map_err(failure)?;
            Ok(ServiceStatus {
                version: status.version,
                models_loaded: status.models_loaded,
                memory_used: status.model_memory_used,
                // oMLX gives 0 or null when it has no limit.
                memory_max: status.model_memory_max.filter(|max| *max > 0),
            })
        })
    }
}

pub fn failure(error: Error) -> Failure {
    match error {
        Error::Unreachable => Failure::ServiceUnreachable,
        Error::KeyRefused => Failure::KeyRefused,
        Error::ModelMissing => Failure::ModelMissing,
        Error::TimedOut | Error::Suppressed | Error::Unusable => Failure::RecognitionFailing,
    }
}

/// Keeps only the kind of error, because its text holds the address.
fn category(error: reqwest::Error) -> Error {
    if error.is_connect() {
        Error::Unreachable
    } else if error.is_timeout() {
        Error::TimedOut
    } else {
        Error::Unusable
    }
}
