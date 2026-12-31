//! Recognizes speech by sending overlapping windows of recent audio to oMLX.

use std::future::pending;
use std::pin::Pin;
use std::sync::Arc;
use std::time::Duration;

use tokio::sync::mpsc;
use tokio::time::Instant;

use super::omlx::{Error, Omlx, failure};
use crate::app::session::{Pending, Recognition, Recognized, Recognizer};
use crate::app::settings::Transcription;
use crate::app::status::Reporter;
use crate::domain::audio::{Audio, Interval, SAMPLE_RATE};
use crate::domain::session::Failure;
use crate::domain::status::{Feature, Problem, Response};
use crate::domain::windows::{Step, Window, Windows};

/// The first request can wait for the model to load.
const FIRST_DEADLINE: Duration = Duration::from_secs(50);
const DEADLINE: Duration = Duration::from_secs(5);
/// Requests that may fail in a row before the session ends.
const MOST_UNREACHABLE: u32 = 3;
const MOST_FAILED: u32 = 6;

pub struct Rolling {
    omlx: Arc<Omlx>,
    status: Reporter,
}

impl Rolling {
    pub fn new(omlx: Arc<Omlx>, status: Reporter) -> Self {
        Self { omlx, status }
    }
}

impl Recognizer for Rolling {
    fn check(&self, settings: &Transcription) -> Pending<Result<(), Failure>> {
        let (omlx, chosen) = (self.omlx.clone(), settings.model.clone());
        Box::pin(async move {
            let models = omlx.models().await.map_err(failure)?;
            if !models.contains(&chosen) {
                return Err(Failure::ModelMissing);
            }
            // Being listed does not prove that a model works, and this also loads it.
            let silence = vec![0; SAMPLE_RATE as usize];
            match omlx.transcribe(&chosen, &silence, FIRST_DEADLINE).await {
                // Made-up words for silence still prove that it runs.
                Ok(_) | Err(Error::Suppressed) => Ok(()),
                Err(error) => Err(failure(error)),
            }
        })
    }

    fn start(&self, session: u64, settings: &Transcription) -> Recognition {
        let samples = |seconds| u64::from(seconds) * SAMPLE_RATE;
        let (audio, input) = mpsc::channel(64);
        let (sender, results) = mpsc::unbounded_channel();
        let running = Running {
            omlx: self.omlx.clone(),
            status: self.status.clone(),
            model: settings.model.clone(),
            session,
            sequence: 0,
            failed_in_a_row: 0,
            windows: Windows::new(
                samples(settings.window_seconds),
                samples(settings.interval_seconds),
            ),
            results: sender,
        };
        tokio::spawn(running.run(input));
        Recognition { audio, results }
    }
}

struct Running {
    omlx: Arc<Omlx>,
    status: Reporter,
    model: String,
    session: u64,
    sequence: u64,
    failed_in_a_row: u32,
    windows: Windows,
    results: mpsc::UnboundedSender<Recognized>,
}

struct Reply {
    interval: Interval,
    text: Result<String, Error>,
}

type Request = Pin<Box<dyn Future<Output = Reply> + Send>>;

impl Running {
    async fn run(mut self, mut input: mpsc::Receiver<Audio>) {
        let results = self.results.clone();
        let mut request: Option<Request> = None;
        let mut finishing = false;
        loop {
            while request.is_none() {
                match self.windows.next() {
                    Some(Step::Recognize(window)) => request = Some(self.request(window)),
                    Some(Step::Missed(interval)) => self.missed(interval),
                    Some(Step::Gap(interval)) => {
                        let gap = Duration::from_millis(interval.millis());
                        self.status.problem(Problem::AudioGap(gap));
                        self.send(Recognized::Missed(interval));
                    }
                    None if finishing => return,
                    None => break,
                }
            }
            tokio::select! {
                // Dropping the request also ends its connection.
                () = results.closed() => return,
                audio = input.recv(), if !finishing => match audio {
                    Some(Audio::Frame { start, samples }) => self.windows.push(start, &samples),
                    Some(Audio::Gap(interval)) => self.windows.gap(interval),
                    None => {
                        self.windows.finish();
                        finishing = true;
                    }
                },
                reply = answered(&mut request) => {
                    request = None;
                    if let Some(failure) = self.apply(reply) {
                        self.send(Recognized::Failed(failure));
                        return;
                    }
                }
            }
        }
    }

    fn missed(&self, interval: Interval) {
        let missed = Duration::from_millis(interval.millis());
        self.status.problem(Problem::NotTranscribed(missed));
        self.send(Recognized::Missed(interval));
    }

    fn send(&self, result: Recognized) {
        // If the session is gone, `run` ends at its next step.
        let _ = self.results.send(result);
    }

    fn request(&mut self, window: Window) -> Request {
        self.sequence += 1;
        let status = self.status.clone();
        let (omlx, model) = (self.omlx.clone(), self.model.clone());
        let (session_id, sequence) = (self.session, self.sequence);
        let Window { interval, samples } = window;
        let behind = Interval::new(interval.end, self.windows.end().max(interval.end));
        Box::pin(async move {
            let sent = Instant::now();
            let text = omlx.transcribe(&model, &samples, DEADLINE).await;
            let took = sent.elapsed();
            if text.is_ok() {
                let audio = Duration::from_millis(interval.millis());
                status.response(Feature::Transcription, Response::audio(took, audio));
            }
            let result = text.as_ref().map_or_else(
                |error| format!("{error:?}"),
                |text| if text.is_empty() { "Empty" } else { "Text" }.to_owned(),
            );
            tracing::info!(
                session_id,
                sequence,
                start = interval.start,
                end = interval.end,
                behind_ms = behind.millis(),
                duration_ms = took.as_millis() as u64,
                result,
                "recognition request"
            );
            Reply { interval, text }
        })
    }

    /// Passes a reply on. Returns why recognition cannot continue, if it cannot.
    fn apply(&mut self, Reply { interval, text }: Reply) -> Option<Failure> {
        let error = match text {
            Ok(text) => {
                self.failed_in_a_row = 0;
                if let Some(missed) = self.windows.recognized(interval) {
                    self.missed(missed);
                }
                self.send(Recognized::Reading { interval, text });
                return None;
            }
            Err(error) => error,
        };
        self.windows.failed();
        self.status.problem(Problem::TranscriptionFailed(error));
        self.failed_in_a_row += 1;
        let most = match error {
            Error::KeyRefused | Error::ModelMissing => 1,
            Error::Unreachable => MOST_UNREACHABLE,
            Error::TimedOut | Error::Unusable => MOST_FAILED,
            // The service works, so a noisy stretch must not end the session.
            Error::Suppressed => {
                self.failed_in_a_row = 0;
                return None;
            }
        };
        (self.failed_in_a_row >= most).then(|| failure(error))
    }
}

async fn answered(request: &mut Option<Request>) -> Reply {
    match request {
        Some(request) => request.await,
        None => pending().await,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::connection::Key;
    use crate::app::settings::{Address, MODEL};
    use crate::app::status::{ModelService, Status};
    use crate::domain::status::Kind;
    use std::io::{Read, Write};
    use std::net::{TcpListener, TcpStream};
    use std::sync::Mutex;
    use std::thread;

    /// A local service that answers each transcription with the next scripted reply.
    struct Service {
        endpoint: String,
        requests: Arc<Mutex<Vec<String>>>,
    }

    type Script = Box<dyn FnMut(usize) -> (u16, String) + Send>;

    impl Service {
        fn start(mut script: Script) -> Self {
            let listener = TcpListener::bind("127.0.0.1:0").unwrap();
            let endpoint = format!("http://{}", listener.local_addr().unwrap());
            let requests = Arc::new(Mutex::new(Vec::new()));
            let seen = requests.clone();
            thread::spawn(move || {
                let mut transcriptions = 0;
                for stream in listener.incoming() {
                    let mut stream = stream.unwrap();
                    let request = read_request(&mut stream);
                    let (status, body) = if request.starts_with("GET /v1/models") {
                        let model = format!(
                            r#"{{"data":[{{"id":"{MODEL}"}},{{"id":"other","model_type":"audio_stt"}},{{"id":"Voxtral-Mini","model_type":"audio_stt"}},{{"id":"chat","model_type":"llm"}}]}}"#
                        );
                        (200, model)
                    } else {
                        transcriptions += 1;
                        script(transcriptions)
                    };
                    seen.lock().unwrap().push(request);
                    let _ = write!(
                        stream,
                        "HTTP/1.1 {status} X\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                        body.len()
                    );
                }
            });
            Self { endpoint, requests }
        }

        fn recognizer(&self) -> Rolling {
            rolling(Omlx::at(self.endpoint.clone(), key().as_ref()))
        }
    }

    fn key() -> Option<Key> {
        Key::new("secret")
    }

    fn default() -> Transcription {
        Transcription::default()
    }

    fn rolling(omlx: Omlx) -> Rolling {
        let omlx = Arc::new(omlx);
        let (_, status) = Status::new(omlx.clone());
        Rolling::new(omlx, status)
    }

    fn read_request(stream: &mut TcpStream) -> String {
        let mut request = Vec::new();
        let mut buffer = [0; 65_536];
        loop {
            let read = stream.read(&mut buffer).unwrap();
            request.extend_from_slice(&buffer[..read]);
            let text = String::from_utf8_lossy(&request);
            let Some(head) = text.find("\r\n\r\n") else {
                continue;
            };
            let length: usize = text[..head]
                .lines()
                .filter_map(|line| line.split_once(": "))
                .find(|(name, _)| name.eq_ignore_ascii_case("content-length"))
                .map_or(0, |(_, length)| length.parse().unwrap());
            if read == 0 || request.len() >= text[..head].len() + 4 + length {
                return text.into_owned();
            }
        }
    }

    fn text(text: &str) -> (u16, String) {
        (200, format!(r#"{{"text":"{text}","language":"en"}}"#))
    }

    async fn hear(recognition: &Recognition, second: u64) {
        let frame = Audio::Frame {
            start: second * SAMPLE_RATE,
            samples: vec![0; SAMPLE_RATE as usize],
        };
        recognition.audio.send(frame).await.unwrap();
    }

    fn seconds(start: u64, end: u64) -> Interval {
        Interval::new(start * SAMPLE_RATE, end * SAMPLE_RATE)
    }

    fn reading(end: u64, text: &str) -> Recognized {
        Recognized::Reading {
            interval: seconds(0, end),
            text: text.into(),
        }
    }

    #[tokio::test]
    async fn sends_growing_windows_and_finishes() {
        let service = Service::start(Box::new(|count| text(&format!("reading {count}"))));
        let recognizer = service.recognizer();
        recognizer.check(&default()).await.unwrap();
        let mut recognition = recognizer.start(1, &default());
        for second in 0..2 {
            hear(&recognition, second).await;
            let expected = reading(second + 1, &format!("reading {}", second + 2));
            assert_eq!(recognition.results.recv().await, Some(expected));
        }
        drop(recognition.audio);
        assert_eq!(recognition.results.recv().await, None);
        let requests = service.requests.lock().unwrap();
        let sent = requests.last().unwrap();
        for part in ["authorization: Bearer secret", MODEL, "RIFF", "audio.wav"] {
            assert!(sent.contains(part), "{part}");
        }
        assert!(!sent.contains("prompt"));
    }

    #[tokio::test]
    async fn uses_the_chosen_model_window_and_interval() {
        let service = Service::start(Box::new(|count| text(&format!("reading {count}"))));
        let recognizer = service.recognizer();
        let mut settings = Transcription {
            model: "other".into(),
            window_seconds: 6,
            interval_seconds: 2,
        };
        let mut recognition = recognizer.start(1, &settings);
        for second in 0..8 {
            hear(&recognition, second).await;
            if second % 2 == 1 {
                let interval = seconds((second + 1).saturating_sub(6), second + 1);
                let text = format!("reading {}", second.div_ceil(2));
                let expected = Recognized::Reading { interval, text };
                assert_eq!(recognition.results.recv().await, Some(expected));
            }
        }
        let sent = service.requests.lock().unwrap().join("");
        assert!(sent.contains("other") && !sent.contains(MODEL));
        recognizer.check(&settings).await.unwrap();
        for missing in ["chat", "gone", "Voxtral-Mini"] {
            settings.model = missing.into();
            let checked = recognizer.check(&settings).await;
            assert_eq!(checked, Err(Failure::ModelMissing));
        }
    }

    #[tokio::test]
    async fn a_new_address_and_key_are_used_by_the_next_request() {
        let service = Service::start(Box::new(|_| text("")));
        let omlx = Omlx::new(Address::default(), None);
        let used = omlx.clone();
        let port = service.endpoint.rsplit(':').next().unwrap();
        let address = Address {
            port: port.parse().unwrap(),
            ..Address::default()
        };
        omlx.connect(address, None);
        assert_eq!(used.speech_models().await, Err(Error::KeyRefused));
        omlx.connect(address, key().as_ref());
        assert_eq!(used.speech_models().await.unwrap(), [MODEL, "other"]);
        let requests = service.requests.lock().unwrap();
        assert!(requests.last().unwrap().contains("Bearer secret"));
    }

    #[tokio::test]
    async fn names_are_asked_for_in_a_fixed_form() {
        use crate::app::name_checking::TextModel;
        let chat = |content: &str, reason: &str| {
            let message = serde_json::json!({"content": content});
            let choice = serde_json::json!({"message": message, "finish_reason": reason});
            let usage = r#"{"completion_tokens":12,"generation_duration":0.25}"#;
            (200, format!(r#"{{"choices":[{choice}],"usage":{usage}}}"#))
        };
        let good = r#"[{"heard":"Harland","name":"Haaland"}]"#;
        let service = Service::start(Box::new(move |count| match count {
            1 => chat(good, "stop"),
            2 => chat("Nothing was misheard.", "stop"),
            3 => chat(r#"{"heard":"a"}"#, "stop"),
            4 => chat(good, "length"),
            5 => (200, r#"{"choices":[]}"#.into()),
            _ => (404, String::new()),
        }));
        let omlx = Omlx::at(service.endpoint.clone(), key().as_ref());
        let ask = || TextModel::find_names(&omlx, "chosen", "Names: \"A\"", "Harland shoots");
        let answer = ask().await.unwrap();
        assert_eq!(answer.fixes[0].name, "Haaland");
        assert_eq!(answer.tokens, 12);
        assert_eq!(answer.generating, Duration::from_millis(250));
        for expected in [
            Error::Unusable,
            Error::Unusable,
            Error::Suppressed,
            Error::Unusable,
            Error::ModelMissing,
        ] {
            assert_eq!(ask().await.err(), Some(expected));
        }
        assert_eq!(omlx.text_models().await.unwrap(), [MODEL, "chat"]);
        let sent = service.requests.lock().unwrap()[0].clone();
        let body = sent.split_once("\r\n\r\n").unwrap().1;
        let body: serde_json::Value = serde_json::from_str(body).unwrap();
        assert_eq!(body["model"], "chosen");
        assert_eq!(body["temperature"], 0);
        assert_eq!(body["chat_template_kwargs"]["enable_thinking"], false);
        assert_eq!(body["messages"][1]["content"], "Caption: Harland shoots");
    }

    #[tokio::test]
    async fn translations_send_every_setting() {
        use crate::app::name_checking::TextModel;
        use crate::app::translation::Question;
        let reply = |reason: &str| {
            let message = r#"{"content":"골입니다."}"#;
            let choice = format!(r#"{{"message":{message},"finish_reason":"{reason}"}}"#);
            (200, format!(r#"{{"choices":[{choice}]}}"#))
        };
        let service = Service::start(Box::new(move |count| match count {
            1 => reply("stop"),
            _ => reply("length"),
        }));
        let omlx = Omlx::at(service.endpoint.clone(), key().as_ref());
        let question = Question {
            model: "chosen",
            prompt: "Goal!".into(),
            settings: Default::default(),
        };
        let first = TextModel::translate(&omlx, question.clone()).await.unwrap();
        assert_eq!(first.text, "골입니다.");
        let long = TextModel::translate(&omlx, question).await;
        assert_eq!(long.err(), Some(Error::Suppressed));
        let sent = service.requests.lock().unwrap()[0].clone();
        let body = sent.split_once("\r\n\r\n").unwrap().1;
        let body: serde_json::Value = serde_json::from_str(body).unwrap();
        let expected = serde_json::json!({
            "model": "chosen",
            "messages": [{"role": "user", "content": "Goal!"}],
            "temperature": 0.0,
            "top_p": 0.6,
            "top_k": 20,
            "min_p": 0,
            "repetition_penalty": 1.05,
            "presence_penalty": 0,
            "frequency_penalty": 0,
            "max_tokens": 200,
        });
        assert_eq!(body, expected);
    }

    #[tokio::test]
    async fn long_and_broken_replies_leave_audio_to_the_next_window() {
        let service = Service::start(Box::new(|count| match count {
            1 => text(&"go ".repeat(100)),
            2 => (200, "not json".into()),
            3 => (500, String::new()),
            _ => text("now"),
        }));
        let omlx = Arc::new(Omlx::at(service.endpoint.clone(), key().as_ref()));
        let (mut status, reporter) = Status::new(omlx.clone());
        let mut recognition = Rolling::new(omlx, reporter).start(1, &default());
        for second in 0..4 {
            hear(&recognition, second).await;
            while service.requests.lock().unwrap().len() <= second as usize {
                tokio::time::sleep(Duration::from_millis(5)).await;
            }
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
        assert_eq!(recognition.results.recv().await, Some(reading(4, "now")));
        status.collect();
        assert_eq!(status.problems.count(Kind::Failed), 3);
        assert_eq!(status.problems.count(Kind::MissedAudio), 0);
        assert!(status.transcription.latest().is_some());
    }

    #[tokio::test]
    async fn a_failed_last_window_is_missed_audio() {
        let service = Service::start(Box::new(|_| (500, String::new())));
        let mut recognition = service.recognizer().start(1, &default());
        hear(&recognition, 0).await;
        drop(recognition.audio);
        assert_eq!(
            recognition.results.recv().await,
            Some(Recognized::Missed(seconds(0, 1)))
        );
        assert_eq!(recognition.results.recv().await, None);
    }

    #[tokio::test]
    async fn a_refused_key_or_missing_model_ends_recognition() {
        for (status, failure) in [(401, Failure::KeyRefused), (404, Failure::ModelMissing)] {
            let service = Service::start(Box::new(move |_| (status, String::new())));
            assert_eq!(service.recognizer().check(&default()).await, Err(failure));
            let mut recognition = service.recognizer().start(1, &default());
            hear(&recognition, 0).await;
            assert_eq!(
                recognition.results.recv().await,
                Some(Recognized::Failed(failure))
            );
        }
    }

    #[tokio::test]
    async fn the_service_status_is_read_or_its_failure_given() {
        let service = Service::start(Box::new(|count| {
            match count {
            1 => (
                200,
                r#"{"version":"0.8.9","models_loaded":3,"model_memory_used":5,"model_memory_max":9,"x":0}"#
                    .into(),
            ),
            2 | 3 => {
                let max = if count == 2 { "0" } else { "null" };
                (200, format!(r#"{{"version":"1","models_loaded":0,"model_memory_used":5,"model_memory_max":{max}}}"#))
            }
            _ => (500, "secret detail".into()),
        }
        }));
        let omlx = Omlx::at(service.endpoint.clone(), key().as_ref());
        let status = omlx.status().await.unwrap();
        assert_eq!(status.memory_max, Some(9));
        for _ in 0..2 {
            assert_eq!(omlx.status().await.unwrap().memory_max, None);
        }
        assert_eq!(
            (status.version.as_str(), status.models_loaded),
            ("0.8.9", 3)
        );
        assert_eq!(omlx.status().await, Err(Failure::RecognitionFailing));
    }

    #[tokio::test]
    async fn an_unreachable_service_is_reported() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let endpoint = format!("http://{}", listener.local_addr().unwrap());
        drop(listener);
        let gone = rolling(Omlx::at(endpoint, key().as_ref()));
        assert_eq!(
            gone.check(&default()).await,
            Err(Failure::ServiceUnreachable)
        );
        let keyless = rolling(Omlx::new(Address::default(), None));
        assert_eq!(keyless.check(&default()).await, Err(Failure::KeyRefused));
    }

    #[tokio::test]
    async fn a_slow_reply_times_out_and_dropping_the_results_cancels_it() {
        let service = Service::start(Box::new(|_| {
            thread::sleep(Duration::from_millis(300));
            text("late")
        }));
        let omlx = Omlx::at(service.endpoint.clone(), key().as_ref());
        let result = omlx.transcribe(MODEL, &[0; 16_000], Duration::from_millis(50));
        assert_eq!(result.await, Err(Error::TimedOut));

        let recognition = service.recognizer().start(1, &default());
        hear(&recognition, 0).await;
        drop(recognition.results);
        // The task drops its input when it ends.
        tokio::time::timeout(Duration::from_millis(200), recognition.audio.closed())
            .await
            .unwrap();
    }
}
