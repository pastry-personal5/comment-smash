//! Talks to the local oMLX service. Nothing here leaves the Mac.

use std::sync::{Arc, PoisonError, RwLock};
use std::time::Duration;

use reqwest::header::{AUTHORIZATION, HeaderValue};
use reqwest::multipart::{Form, Part};
use reqwest::{Client, Method, RequestBuilder, StatusCode, redirect};
use serde::Deserialize;

use super::pcm;
use crate::app::connection::Key;
use crate::app::session::Pending;
use crate::app::settings::Address;
use crate::app::status::{ModelService, ServiceStatus};
use crate::domain::audio::SAMPLE_RATE;
use crate::domain::session::Failure;
pub use crate::domain::status::RequestFailure as Error;

/// Replies are short. A larger one is a mistake.
const LARGEST_REPLY: usize = 1 << 20;
const MODELS_DEADLINE: Duration = Duration::from_secs(5);
const STATUS_DEADLINE: Duration = Duration::from_secs(3);
const CONNECT: Duration = Duration::from_secs(2);
/// Fast speech stays well below this. Longer replies are the model repeating itself.
const BYTES_PER_SECOND: usize = 40;

/// Every clone uses the same target.
#[derive(Clone)]
pub struct Omlx {
    client: Client,
    target: Arc<RwLock<Target>>,
}

/// Kept together, so a key is never sent to an address it was not meant for.
struct Target {
    endpoint: String,
    key: Option<HeaderValue>,
}

impl Target {
    fn new(endpoint: String, key: Option<&Key>) -> Self {
        let key = key.and_then(|key| {
            let mut value = HeaderValue::from_str(&format!("Bearer {}", key.reveal())).ok()?;
            value.set_sensitive(true);
            Some(value)
        });
        Self { endpoint, key }
    }
}

fn endpoint(address: Address) -> String {
    format!("http://{}", address.socket())
}

#[derive(Deserialize)]
struct Models {
    data: Vec<Model>,
}

#[derive(Deserialize)]
struct Model {
    id: String,
    /// oMLX adds this.
    model_type: Option<String>,
}

#[derive(Deserialize)]
struct Transcription {
    text: String,
}

impl Omlx {
    pub fn new(address: Address, key: Option<&Key>) -> Self {
        Self::at(endpoint(address), key)
    }

    pub fn at(endpoint: String, key: Option<&Key>) -> Self {
        let client = Client::builder()
            .no_proxy()
            .redirect(redirect::Policy::none())
            .connect_timeout(CONNECT)
            .build()
            .expect("the options are fixed, and macOS always has its certificates");
        Self {
            client,
            target: Arc::new(RwLock::new(Target::new(endpoint, key))),
        }
    }

    fn request(&self, method: Method, path: &str) -> Result<RequestBuilder, Error> {
        let target = self.target.read().unwrap_or_else(PoisonError::into_inner);
        let key = target.key.clone().ok_or(Error::KeyRefused)?;
        let request = self
            .client
            .request(method, format!("{}{path}", target.endpoint));
        Ok(request.header(AUTHORIZATION, key))
    }

    /// Leaves out models that oMLX says do something else.
    pub async fn models(&self) -> Result<Vec<String>, Error> {
        let request = self.request(Method::GET, "/v1/models")?;
        let models: Models = self.send(request, MODELS_DEADLINE).await?;
        let speech = models.data.into_iter().filter(|model| {
            let kind = model.model_type.as_deref();
            kind.is_none_or(|kind| kind == "audio_stt")
        });
        Ok(speech.map(|model| model.id).collect())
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
        let request = self
            .request(Method::POST, "/v1/audio/transcriptions")?
            .multipart(form);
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
        let mut reply = request.timeout(deadline).send().await.map_err(category)?;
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
            let request = omlx.request(Method::GET, "/api/status").map_err(failure)?;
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

    fn speech_models(&self) -> Pending<Result<Vec<String>, Error>> {
        let omlx = self.clone();
        Box::pin(async move { omlx.models().await })
    }

    fn connect(&self, address: Address, key: Option<&Key>) {
        let target = Target::new(endpoint(address), key);
        *self.target.write().unwrap_or_else(PoisonError::into_inner) = target;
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
