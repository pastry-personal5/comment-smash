//! Talks to the local oMLX service. Nothing here leaves the Mac.

use std::sync::{Arc, PoisonError, RwLock};
use std::time::Duration;

use reqwest::header::{AUTHORIZATION, CONTENT_TYPE, HeaderValue};
use reqwest::multipart::{Form, Part};
use reqwest::{Client, Method, RequestBuilder, StatusCode, redirect};
use serde::Deserialize;
use serde_json::{Value, json};

use super::pcm;
use crate::app::connection::Key;
use crate::app::name_checking::{Answer, TextModel};
use crate::app::session::Pending;
use crate::app::settings::Address;
use crate::app::status::{ModelService, ServiceStatus};
use crate::app::translation::{Question, Reply};
use crate::domain::audio::SAMPLE_RATE;
use crate::domain::session::Failure;
pub use crate::domain::status::RequestFailure as Error;

/// Replies are short. A larger one is a mistake.
const LARGEST_REPLY: usize = 1 << 20;
const MODELS_DEADLINE: Duration = Duration::from_secs(5);
const STATUS_DEADLINE: Duration = Duration::from_secs(3);
/// Enough for six names. A caption never holds more.
const NAME_TOKENS: u32 = 200;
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

#[derive(Deserialize)]
struct Chat {
    choices: Vec<Choice>,
    #[serde(default)]
    usage: Usage,
}

#[derive(Deserialize)]
struct Choice {
    message: Message,
    finish_reason: Option<String>,
}

#[derive(Deserialize)]
struct Message {
    content: String,
}

#[derive(Default, Deserialize)]
#[serde(default)]
struct Usage {
    completion_tokens: u32,
    /// Seconds. oMLX adds this.
    generation_duration: f32,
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

    pub async fn models(&self) -> Result<Vec<String>, Error> {
        let mut models = self.models_for(&["audio_stt"]).await?;
        // Voxtral is made for live streams and was never tested with rolling windows.
        models.retain(|model| !model.to_lowercase().contains("voxtral"));
        Ok(models)
    }

    /// Leaves out models that oMLX says do something else.
    async fn models_for(&self, kinds: &[&str]) -> Result<Vec<String>, Error> {
        let request = self.request(Method::GET, "/v1/models")?;
        let models: Models = self.send(request, MODELS_DEADLINE).await?;
        let fitting = models.data.into_iter().filter(|model| {
            let kind = model.model_type.as_deref();
            kind.is_none_or(|kind| kinds.contains(&kind))
        });
        Ok(fitting.map(|model| model.id).collect())
    }

    async fn find_names(
        &self,
        model: &str,
        instructions: &str,
        caption: &str,
    ) -> Result<Answer, Error> {
        let text = json!({"type": "string", "maxLength": 60});
        let fix = json!({
            "type": "object",
            "properties": {"heard": text, "name": text},
            "required": ["heard", "name"],
            "additionalProperties": false,
        });
        let schema = json!({"type": "array", "maxItems": 6, "items": fix});
        // Every setting is sent, because those saved in oMLX are for other uses.
        let body = json!({
            "model": model,
            "messages": [
                {"role": "system", "content": instructions},
                {"role": "user", "content": format!("Caption: {caption}")},
            ],
            "temperature": 0,
            "top_p": 1,
            "repetition_penalty": 1,
            "presence_penalty": 0,
            "frequency_penalty": 0,
            "max_tokens": NAME_TOKENS,
            "chat_template_kwargs": {"enable_thinking": false},
            // Without it, Qwen4 explains itself at length.
            "response_format": {
                "type": "json_schema",
                "json_schema": {"name": "fixes", "strict": true, "schema": schema},
            },
        });
        let reply = self.chat(&body).await?;
        let fixes = serde_json::from_str(&reply.text);
        Ok(Answer {
            fixes: fixes.map_err(|_| Error::Unusable)?,
            tokens: reply.tokens,
            generating: reply.generating,
        })
    }

    async fn translate(&self, question: &Question) -> Result<Reply, Error> {
        let settings = &question.settings;
        // Every setting is sent, because those saved in oMLX are wrong for translation.
        self.chat(&json!({
            "model": question.model,
            "messages": [{"role": "user", "content": question.prompt}],
            "temperature": settings.temperature,
            "top_p": settings.top_p,
            "top_k": settings.top_k,
            "min_p": 0,
            "repetition_penalty": settings.repetition_penalty,
            "presence_penalty": 0,
            "frequency_penalty": 0,
            "max_tokens": settings.max_tokens,
        }))
        .await
    }

    pub async fn chat(&self, body: &Value) -> Result<Reply, Error> {
        let request = self
            .request(Method::POST, "/v1/chat/completions")?
            .header(CONTENT_TYPE, "application/json")
            .body(body.to_string());
        let chat: Chat = self.receive(request).await?;
        let choice = chat.choices.into_iter().next().ok_or(Error::Unusable)?;
        if choice.finish_reason.as_deref() == Some("length") {
            return Err(Error::Suppressed);
        }
        let generating = Duration::try_from_secs_f32(chat.usage.generation_duration);
        Ok(Reply {
            text: choice.message.content,
            tokens: chat.usage.completion_tokens,
            generating: generating.unwrap_or_default(),
        })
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
        self.receive(request.timeout(deadline)).await
    }

    async fn receive<T: serde::de::DeserializeOwned>(
        &self,
        request: RequestBuilder,
    ) -> Result<T, Error> {
        let mut reply = request.send().await.map_err(category)?;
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

    fn text_models(&self) -> Pending<Result<Vec<String>, Error>> {
        let omlx = self.clone();
        // Qwen4 is listed as a vision model.
        Box::pin(async move { omlx.models_for(&["llm", "vlm"]).await })
    }

    fn connect(&self, address: Address, key: Option<&Key>) {
        let target = Target::new(endpoint(address), key);
        *self.target.write().unwrap_or_else(PoisonError::into_inner) = target;
    }
}

impl TextModel for Omlx {
    fn find_names(
        &self,
        model: &str,
        instructions: &str,
        caption: &str,
    ) -> Pending<Result<Answer, Error>> {
        let (omlx, model) = (self.clone(), model.to_owned());
        let (instructions, caption) = (instructions.to_owned(), caption.to_owned());
        Box::pin(async move { Omlx::find_names(&omlx, &model, &instructions, &caption).await })
    }

    fn translate(&self, question: Question) -> Pending<Result<Reply, Error>> {
        let omlx = self.clone();
        Box::pin(async move { Omlx::translate(&omlx, &question).await })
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
