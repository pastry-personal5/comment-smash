//! Runs one session: opens the audio, passes it to the recognizer and publishes snapshots.

use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use tokio::sync::{mpsc, oneshot, watch};
use tokio::time::{Instant, timeout, timeout_at};
use tracing::Instrument;

use super::settings::Transcription;
use crate::domain::audio::{Audio, Interval};
use crate::domain::captions::Assembly;
use crate::domain::session::{AudioSource, Failure, Outcome, Snapshot, State};

/// Long enough for oMLX to load the model.
const STARTUP: Duration = Duration::from_secs(60);
/// How long Stop waits for the last captions.
const FINALIZATION: Duration = Duration::from_secs(10);

pub type Pending<T> = Pin<Box<dyn Future<Output = T> + Send>>;

pub enum AudioEvent {
    Audio(Audio),
    Failed(Failure),
}

/// Audio from an open source. The source ends the events itself after `stop` is sent or dropped,
/// so that the last samples still arrive.
pub struct AudioInput {
    pub events: mpsc::Receiver<AudioEvent>,
    pub stop: oneshot::Sender<()>,
}

pub trait AudioInputs: Send + Sync {
    fn open(&self, source: AudioSource) -> Pending<Result<AudioInput, Failure>>;
}

#[derive(Debug, Clone, PartialEq)]
pub enum Recognized {
    /// The text read from one window, in order. It can be empty.
    Reading { interval: Interval, text: String },
    /// Audio that will have no captions, because it was never captured or never decoded.
    Missed(Interval),
    /// Recognition cannot go on.
    Failed(Failure),
}

/// A running recognizer. Dropping `audio` asks it to finish. It then ends `results`.
/// Dropping `results` cancels its work.
pub struct Recognition {
    pub audio: mpsc::Sender<Audio>,
    pub results: mpsc::UnboundedReceiver<Recognized>,
}

pub trait Recognizer: Send + Sync {
    /// Checks that the service can recognize speech now.
    fn check(&self, settings: &Transcription) -> Pending<Result<(), Failure>>;

    /// Call inside a Tokio runtime.
    fn start(&self, session: u64, settings: &Transcription) -> Recognition;
}

pub struct Sessions {
    inputs: Arc<dyn AudioInputs>,
    recognizer: Arc<dyn Recognizer>,
    started: AtomicU64,
}

/// The viewer's side of a session. Dropping `stop` stops it.
pub struct Session {
    pub stop: oneshot::Sender<()>,
    pub snapshots: watch::Receiver<Snapshot>,
    /// Does the work. The snapshots end with it.
    pub work: Pending<()>,
}

impl Sessions {
    pub fn new(inputs: Arc<dyn AudioInputs>, recognizer: Arc<dyn Recognizer>) -> Self {
        Self {
            inputs,
            recognizer,
            started: AtomicU64::new(0),
        }
    }

    pub fn start(&self, source: AudioSource, settings: Transcription) -> Session {
        let session = self.started.fetch_add(1, Ordering::Relaxed) + 1;
        let (stop, stopped) = oneshot::channel();
        let (publisher, snapshots) = watch::channel(Snapshot {
            session,
            state: State::Starting,
            source,
            captions: Vec::new(),
            tail: None,
        });
        let running = Running {
            inputs: self.inputs.clone(),
            recognizer: self.recognizer.clone(),
            captions: Assembly::default(),
            publisher,
            source,
            settings,
            session,
        };
        let span = tracing::info_span!(
            "session",
            session_id = session,
            audio_source = ?source,
            outcome = tracing::field::Empty
        );
        Session {
            stop,
            snapshots,
            work: Box::pin(running.run(stopped).instrument(span)),
        }
    }
}

struct Running {
    inputs: Arc<dyn AudioInputs>,
    recognizer: Arc<dyn Recognizer>,
    captions: Assembly,
    publisher: watch::Sender<Snapshot>,
    source: AudioSource,
    settings: Transcription,
    session: u64,
}

impl Running {
    async fn run(mut self, mut stopped: oneshot::Receiver<()>) {
        tracing::info!("starting");
        let started = tokio::select! {
            biased;
            _ = &mut stopped => Err(Outcome::Cancelled),
            input = self.open() => input.map_err(Outcome::Interrupted),
        };
        let outcome = match started {
            Ok(input) => self.listen(input, stopped).await,
            Err(outcome) => outcome,
        };
        self.captions.close();
        tracing::Span::current().record("outcome", tracing::field::debug(outcome));
        match outcome {
            Outcome::Interrupted(reason) => tracing::error!(?reason, "session interrupted"),
            Outcome::Incomplete => tracing::warn!("last captions incomplete"),
            Outcome::Stopped | Outcome::Cancelled => tracing::info!("stopped"),
        }
        self.publish(State::Ended(outcome));
    }

    async fn open(&self) -> Result<AudioInput, Failure> {
        timeout(STARTUP, self.recognizer.check(&self.settings))
            .await
            .unwrap_or(Err(Failure::RecognitionFailing))?;
        self.inputs.open(self.source).await
    }

    async fn listen(&mut self, input: AudioInput, stopped: oneshot::Receiver<()>) -> Outcome {
        let AudioInput {
            events: mut input,
            stop: stop_input,
        } = input;
        let Recognition { audio, mut results } =
            self.recognizer.start(self.session, &self.settings);
        let mut stop_input = Some(stop_input);
        let mut audio = Some(audio);
        let mut stopped = Some(stopped);
        // Set when finishing starts. Until then nothing has a deadline.
        let mut deadline: Option<Instant> = None;
        // Whether the newest audio had no captions, which no later caption can show.
        let mut ends_missed = false;
        self.publish(State::Listening);
        tracing::info!("listening");

        loop {
            tokio::select! {
                biased;
                () = until(deadline) => return Outcome::Incomplete,
                () = requested(&mut stopped) => {
                    stopped = None;
                    // Dropping this tells the source to stop.
                    stop_input = None;
                    deadline.get_or_insert_with(|| Instant::now() + FINALIZATION);
                    self.publish(State::Finishing);
                    tracing::info!("finishing");
                }
                result = results.recv() => match result {
                    Some(result) => {
                        ends_missed = matches!(result, Recognized::Missed(_));
                        if let Some(failure) = self.apply(result) {
                            return if deadline.is_some() {
                                Outcome::Incomplete
                            } else {
                                Outcome::Interrupted(failure)
                            };
                        }
                        self.publish(self.state(deadline));
                    }
                    None if audio.is_none() && ends_missed => return Outcome::Incomplete,
                    None if audio.is_none() => return Outcome::Stopped,
                    None => return Outcome::Interrupted(Failure::RecognitionFailing),
                },
                event = input.recv(), if audio.is_some() => match event {
                    Some(AudioEvent::Audio(next)) => {
                        // The recognizer always takes audio, even while a request is running.
                        if let Some(audio) = &audio {
                            let _ = audio.send(next).await;
                        }
                    }
                    Some(AudioEvent::Failed(failure)) if deadline.is_none() => {
                        return Outcome::Interrupted(failure);
                    }
                    Some(AudioEvent::Failed(_)) | None => {
                        // Stopped, or a replay reached its end.
                        audio = None;
                        if deadline.is_none() {
                            stopped = None;
                            stop_input = None;
                            deadline = Some(Instant::now() + FINALIZATION);
                            self.publish(State::Finishing);
                            tracing::info!("finishing");
                        }
                    }
                },
            }
            debug_assert!(stop_input.is_some() || deadline.is_some());
        }
    }

    fn state(&self, deadline: Option<Instant>) -> State {
        if deadline.is_some() {
            State::Finishing
        } else {
            State::Listening
        }
    }

    fn apply(&mut self, result: Recognized) -> Option<Failure> {
        match result {
            Recognized::Reading { interval, text } => self.captions.read(interval, &text),
            Recognized::Missed(interval) => {
                tracing::warn!(missed_ms = interval.millis(), "audio missed");
                self.captions.gap(interval);
            }
            Recognized::Failed(failure) => return Some(failure),
        }
        None
    }

    fn publish(&self, state: State) {
        self.publisher.send_replace(Snapshot {
            session: self.session,
            state,
            source: self.source,
            captions: self.captions.captions().to_vec(),
            tail: self.captions.tail(),
        });
    }
}

async fn until(deadline: Option<Instant>) {
    match deadline {
        Some(deadline) => {
            let _ = timeout_at(deadline, std::future::pending::<()>()).await;
        }
        None => std::future::pending().await,
    }
}

/// Waits for Stop. After it was handled, waits forever.
async fn requested(stopped: &mut Option<oneshot::Receiver<()>>) {
    match stopped {
        Some(stopped) => {
            let _ = stopped.await;
        }
        None => std::future::pending().await,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::audio::SAMPLE_RATE;
    use std::sync::Mutex;

    fn second(start: u64) -> Interval {
        Interval::new(start * SAMPLE_RATE, (start + 1) * SAMPLE_RATE)
    }

    /// Delivers a second of audio each second until stopped or out of events.
    #[derive(Default)]
    struct Input {
        events: Mutex<Vec<AudioEvent>>,
        never_ends: bool,
        opened: AtomicU64,
    }

    impl Input {
        fn seconds(count: u64) -> Self {
            let frames = (0..count).map(|index| {
                AudioEvent::Audio(Audio::Frame {
                    start: second(index).start,
                    samples: vec![0; SAMPLE_RATE as usize],
                })
            });
            Self {
                events: Mutex::new(frames.collect()),
                never_ends: true,
                opened: AtomicU64::new(0),
            }
        }
    }

    impl AudioInputs for Input {
        fn open(&self, _: AudioSource) -> Pending<Result<AudioInput, Failure>> {
            self.opened.fetch_add(1, Ordering::Relaxed);
            let events = std::mem::take(&mut *self.events.lock().unwrap());
            let never_ends = self.never_ends;
            Box::pin(async move {
                let (sender, receiver) = mpsc::channel(8);
                let (stop, mut stopped) = oneshot::channel::<()>();
                tokio::spawn(async move {
                    for event in events {
                        tokio::select! {
                            _ = &mut stopped => return,
                            () = tokio::time::sleep(Duration::from_secs(1)) => {}
                        }
                        let _ = sender.send(event).await;
                    }
                    if never_ends {
                        let _ = stopped.await;
                    }
                });
                Ok(AudioInput {
                    events: receiver,
                    stop,
                })
            })
        }
    }

    /// Answers the nth frame with the nth result, then sends the last ones when asked to finish.
    #[derive(Default)]
    struct Script {
        check: Option<Result<(), Failure>>,
        results: Vec<Recognized>,
        last: Vec<Recognized>,
        hangs: bool,
        /// What the session passed to `check` and `start`.
        given: Mutex<Vec<Transcription>>,
    }

    impl Recognizer for Script {
        fn check(&self, settings: &Transcription) -> Pending<Result<(), Failure>> {
            self.given.lock().unwrap().push(settings.clone());
            let check = self.check;
            Box::pin(async move {
                match check {
                    Some(result) => result,
                    None => std::future::pending().await,
                }
            })
        }

        fn start(&self, _: u64, settings: &Transcription) -> Recognition {
            self.given.lock().unwrap().push(settings.clone());
            let (audio, mut input) = mpsc::channel(8);
            let (sender, results) = mpsc::unbounded_channel();
            let (mut script, last) = (self.results.clone().into_iter(), self.last.clone());
            let hangs = self.hangs;
            tokio::spawn(async move {
                while input.recv().await.is_some() {
                    if let Some(result) = script.next() {
                        let _ = sender.send(result);
                    }
                }
                for result in last {
                    let _ = sender.send(result);
                }
                if hangs {
                    std::future::pending::<()>().await;
                }
            });
            Recognition { audio, results }
        }
    }

    /// Settings that differ from the first-launch ones.
    fn chosen() -> Transcription {
        Transcription {
            model: "chosen".into(),
            window_seconds: 6,
            interval_seconds: 2,
        }
    }

    fn reading(end: u64, text: &str) -> Recognized {
        Recognized::Reading {
            interval: Interval::new(0, end * SAMPLE_RATE),
            text: text.into(),
        }
    }

    fn ready(results: Vec<Recognized>) -> Script {
        Script {
            check: Some(Ok(())),
            results,
            ..Script::default()
        }
    }

    /// Runs a session, pressing Stop after some seconds, and returns every distinct state and
    /// the last snapshot.
    async fn run(sessions: &Sessions, stop_after: Option<u64>) -> (Vec<State>, Snapshot) {
        let Session {
            stop,
            mut snapshots,
            work,
        } = sessions.start(AudioSource::SystemAudio, chosen());
        let work = tokio::spawn(work);
        let mut states = vec![snapshots.borrow().state];
        let stopping = tokio::spawn(async move {
            match stop_after {
                Some(seconds) => tokio::time::sleep(Duration::from_millis(seconds * 1000)).await,
                None => std::future::pending().await,
            }
            let _ = stop.send(());
        });
        while snapshots.changed().await.is_ok() {
            let state = snapshots.borrow_and_update().state;
            if states.last() != Some(&state) {
                states.push(state);
            }
        }
        work.await.unwrap();
        stopping.abort();
        let last = snapshots.borrow().clone();
        (states, last)
    }

    fn texts(snapshot: &Snapshot) -> Vec<(&str, bool)> {
        let captions = snapshot.captions.iter();
        captions.map(|c| (&*c.text, c.confirmed)).collect()
    }

    #[tokio::test(start_paused = true)]
    async fn stop_applies_the_last_reading_and_keeps_the_rest_unconfirmed() {
        let mut script = ready(vec![
            reading(1, "Saka finds"),
            reading(2, "Saka finds Rice"),
        ]);
        script.last = vec![reading(3, "Saka finds Rice wide")];
        let sessions = Sessions::new(Arc::new(Input::seconds(2)), Arc::new(script));
        let (states, last) = run(&sessions, Some(5)).await;
        assert_eq!(states[..2], [State::Starting, State::Listening]);
        assert_eq!(states.last(), Some(&State::Ended(Outcome::Stopped)));
        assert_eq!(texts(&last), [("Saka finds Rice", true), ("wide", false)]);
        assert_eq!(last.tail, None);
    }

    #[tokio::test(start_paused = true)]
    async fn the_recognizer_gets_the_settings_chosen_before_start() {
        let script = Arc::new(ready(vec![]));
        let sessions = Sessions::new(Arc::new(Input::seconds(1)), script.clone());
        run(&sessions, Some(2)).await;
        assert_eq!(*script.given.lock().unwrap(), [chosen(), chosen()]);
    }

    #[tokio::test(start_paused = true)]
    async fn stop_during_startup_opens_no_audio() {
        let input = Arc::new(Input::seconds(1));
        let sessions = Sessions::new(input.clone(), Arc::new(Script::default()));
        let (states, _) = run(&sessions, Some(2)).await;
        assert_eq!(states, [State::Starting, State::Ended(Outcome::Cancelled)]);
        assert_eq!(input.opened.load(Ordering::Relaxed), 0);
    }

    #[tokio::test(start_paused = true)]
    async fn startup_gives_the_reason_it_failed() {
        for (check, failure) in [
            (None, Failure::RecognitionFailing),
            (Some(Err(Failure::ModelMissing)), Failure::ModelMissing),
        ] {
            let script = Script {
                check,
                ..Script::default()
            };
            let sessions = Sessions::new(Arc::new(Input::seconds(1)), Arc::new(script));
            let (states, _) = run(&sessions, None).await;
            assert_eq!(
                states,
                [State::Starting, State::Ended(Outcome::Interrupted(failure))]
            );
        }
    }

    #[tokio::test(start_paused = true)]
    async fn a_lost_source_keeps_the_captions() {
        let input = Input::seconds(2);
        let lost = AudioEvent::Failed(Failure::AudioLost);
        input.events.lock().unwrap().push(lost);
        let script = ready(vec![reading(1, "Good hands"), reading(2, "Good hands")]);
        let sessions = Sessions::new(Arc::new(input), Arc::new(script));
        let (states, last) = run(&sessions, None).await;
        assert_eq!(
            states.last(),
            Some(&State::Ended(Outcome::Interrupted(Failure::AudioLost)))
        );
        assert_eq!(texts(&last), [("Good hands", true)]);
    }

    #[tokio::test(start_paused = true)]
    async fn a_replay_finishes_by_itself() {
        let mut input = Input::seconds(1);
        input.never_ends = false;
        let sessions = Sessions::new(Arc::new(input), Arc::new(ready(vec![])));
        let (states, _) = run(&sessions, None).await;
        assert_eq!(states.last(), Some(&State::Ended(Outcome::Stopped)));
    }

    #[tokio::test(start_paused = true)]
    async fn finishing_has_a_deadline() {
        let mut script = ready(vec![reading(1, "The corner")]);
        script.hangs = true;
        let sessions = Sessions::new(Arc::new(Input::seconds(1)), Arc::new(script));
        let began = Instant::now();
        let (states, last) = run(&sessions, Some(3)).await;
        assert_eq!(
            states[2..],
            [State::Finishing, State::Ended(Outcome::Incomplete)]
        );
        assert_eq!(texts(&last), [("The corner", false)]);
        assert_eq!(began.elapsed().as_secs(), 3 + FINALIZATION.as_secs());
    }

    #[tokio::test(start_paused = true)]
    async fn a_missed_end_is_incomplete() {
        let mut script = ready(vec![reading(1, "The corner")]);
        script.last = vec![Recognized::Missed(second(1))];
        let sessions = Sessions::new(Arc::new(Input::seconds(2)), Arc::new(script));
        let (states, last) = run(&sessions, Some(4)).await;
        assert_eq!(states.last(), Some(&State::Ended(Outcome::Incomplete)));
        assert_eq!(texts(&last), [("The corner", false)]);
    }

    #[tokio::test(start_paused = true)]
    async fn missed_audio_shows_as_a_gap() {
        let script = ready(vec![
            reading(1, "The corner"),
            Recognized::Missed(second(1)),
            Recognized::Reading {
                interval: second(2),
                text: "comes in".into(),
            },
        ]);
        let sessions = Sessions::new(Arc::new(Input::seconds(3)), Arc::new(script));
        let (_, last) = run(&sessions, Some(4)).await;
        assert_eq!(texts(&last), [("The corner", false), ("comes in", false)]);
        assert_eq!(last.captions[1].gap_before, Some(1000));
    }

    #[tokio::test(start_paused = true)]
    async fn a_restart_has_a_new_id_and_no_old_captions() {
        let script = ready(vec![reading(1, "Good hands")]);
        let sessions = Sessions::new(Arc::new(Input::seconds(1)), Arc::new(script));
        let (_, first) = run(&sessions, Some(2)).await;
        // The input has no more frames, so the second session hears nothing.
        let (_, second) = run(&sessions, Some(2)).await;
        assert_eq!(first.captions.len(), 1);
        assert!(second.session > first.session && second.captions.is_empty());
    }
}
