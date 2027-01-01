//! Runs one session: opens the audio, passes it to the recognizer and publishes snapshots.

use std::future::Future;
use std::pin::{Pin, pin};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use tokio::sync::{mpsc, oneshot, watch};
use tokio::time::{Instant, timeout, timeout_at};
use tracing::Instrument;

use super::name_checking::{Checker, NameChecking, TextModel};
use super::recordings::{Recorder, Switch, Tape};
use super::settings::Transcription;
use super::status::Reporter;
use super::translation::{Translating, Translator};
use crate::domain::audio::{Audio, Interval};
use crate::domain::captions::Assembly;
use crate::domain::corrections::Rules;
use crate::domain::roster::MatchRoster;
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
    texts: Arc<dyn TextModel>,
    status: Reporter,
    recorder: Arc<dyn Recorder>,
    started: AtomicU64,
}

/// The viewer's side of a session. Dropping `stop` stops it.
pub struct Session {
    pub stop: oneshot::Sender<()>,
    pub snapshots: watch::Receiver<Snapshot>,
    /// Takes newer rosters of the same match for name checking.
    pub rosters: mpsc::UnboundedSender<MatchRoster>,
    /// Turns recording on and off.
    pub record: watch::Sender<Switch>,
    /// Does the work. The snapshots end with it.
    pub work: Pending<()>,
}

impl Sessions {
    pub fn new(
        inputs: Arc<dyn AudioInputs>,
        recognizer: Arc<dyn Recognizer>,
        texts: Arc<dyn TextModel>,
        status: Reporter,
        recorder: Arc<dyn Recorder>,
    ) -> Self {
        Self {
            inputs,
            recognizer,
            texts,
            status,
            recorder,
            started: AtomicU64::new(0),
        }
    }

    /// Without `names`, no names are checked. Without `korean`, nothing is translated. `rules`
    /// correct the English in any case.
    pub fn start(
        &self,
        source: AudioSource,
        settings: Transcription,
        names: Option<NameChecking>,
        korean: Option<Translating>,
        rules: Arc<Rules>,
        record: Switch,
    ) -> Session {
        let session = self.started.fetch_add(1, Ordering::Relaxed) + 1;
        let (stop, stopped) = oneshot::channel();
        let (rosters, newer_rosters) = mpsc::unbounded_channel();
        let (record, switch) = watch::channel(record);
        let checks_names = names.is_some();
        let corrects = checks_names || rules.corrects_english();
        let names = corrects.then(|| {
            let (texts, status) = (self.texts.clone(), self.status.clone());
            Checker::new(texts, status, session, names, rules)
        });
        let translates = korean.is_some();
        let korean = korean.map(|options| {
            Translator::new(self.texts.clone(), self.status.clone(), session, options)
        });
        let (publisher, snapshots) = watch::channel(Snapshot {
            session,
            state: State::Starting,
            source,
            captions: Vec::new(),
            tail: None,
            checks: names.as_ref().map(|names| names.checks().clone()),
            translations: korean.as_ref().map(|korean| korean.translations().clone()),
        });
        let running = Running {
            inputs: self.inputs.clone(),
            recognizer: self.recognizer.clone(),
            captions: Assembly::default(),
            names,
            korean,
            newer_rosters,
            tape: Tape::new(self.recorder.clone(), switch, session),
            publisher,
            source,
            settings,
            session,
        };
        let span = tracing::info_span!(
            "session",
            session_id = session,
            audio_source = ?source,
            name_checking = checks_names,
            translation = translates,
            outcome = tracing::field::Empty
        );
        Session {
            stop,
            snapshots,
            rosters,
            record,
            work: Box::pin(running.run(stopped).instrument(span)),
        }
    }
}

struct Running {
    inputs: Arc<dyn AudioInputs>,
    recognizer: Arc<dyn Recognizer>,
    captions: Assembly,
    names: Option<Checker>,
    korean: Option<Translator>,
    newer_rosters: mpsc::UnboundedReceiver<MatchRoster>,
    tape: Tape,
    publisher: watch::Sender<Snapshot>,
    source: AudioSource,
    settings: Transcription,
    session: u64,
}

impl Running {
    async fn run(mut self, mut stopped: oneshot::Receiver<()>) {
        tracing::info!("starting");
        let started = {
            let mut opening = pin!(self.open());
            loop {
                tokio::select! {
                    biased;
                    _ = &mut stopped => break Err(Outcome::Cancelled),
                    input = &mut opening => break input.map_err(Outcome::Interrupted),
                    // Both load their models meanwhile.
                    () = checked(&mut self.names) => {}
                    () = translated(&mut self.korean) => {}
                }
            }
        };
        let outcome = match started {
            Ok(input) => self.listen(input, stopped).await,
            Err(outcome) => outcome,
        };
        self.captions.close();
        self.note();
        if let Some(names) = &mut self.names {
            names.finish();
        }
        if let Some(korean) = &mut self.korean {
            korean.finish();
        }
        tracing::Span::current().record("outcome", tracing::field::debug(outcome));
        match outcome {
            Outcome::Interrupted(reason) => tracing::error!(?reason, "session interrupted"),
            Outcome::Incomplete => tracing::warn!("last captions incomplete"),
            Outcome::Stopped | Outcome::Cancelled => tracing::info!("stopped"),
        }
        self.publish(State::Ended(outcome));
        self.tape.finish(&self.publisher.borrow());
    }

    fn open(&self) -> impl Future<Output = Result<AudioInput, Failure>> + use<> {
        let check = timeout(STARTUP, self.recognizer.check(&self.settings));
        let (inputs, source) = (self.inputs.clone(), self.source);
        async move {
            let ready = check.await;
            ready.unwrap_or(Err(Failure::RecognitionFailing))?;
            inputs.open(source).await
        }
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
                        self.tape.audio(&next);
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
                Some(roster) = self.newer_rosters.recv() => {
                    if let Some(names) = &mut self.names {
                        names.use_roster(roster);
                    }
                }
                () = checked(&mut self.names) => {
                    // A finished check can be what a translation waits for.
                    self.note();
                    self.publish(self.state(deadline));
                }
                () = translated(&mut self.korean) => self.publish(self.state(deadline)),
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
        self.note();
        None
    }

    /// Passes on new captions and name checks.
    fn note(&mut self) {
        let captions = self.captions.captions();
        if let Some(names) = &mut self.names {
            names.note(captions);
        }
        if let Some(korean) = &mut self.korean {
            korean.note(captions, self.names.as_ref().map(Checker::checks));
        }
    }

    fn publish(&mut self, state: State) {
        self.publisher.send_replace(Snapshot {
            session: self.session,
            state,
            source: self.source,
            captions: self.captions.captions().to_vec(),
            tail: self.captions.tail(),
            checks: self.names.as_ref().map(|names| names.checks().clone()),
            translations: self
                .korean
                .as_ref()
                .map(|korean| korean.translations().clone()),
        });
        self.tape.captions(&self.publisher.borrow());
    }
}

/// Waits for the next finished name check. Forever, if names are not checked.
async fn checked(names: &mut Option<Checker>) {
    match names {
        Some(names) => names.next().await,
        None => std::future::pending().await,
    }
}

/// Waits for the next finished translation. Forever, if nothing is translated.
async fn translated(korean: &mut Option<Translator>) {
    match korean {
        Some(korean) => korean.next().await,
        None => std::future::pending().await,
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
    use crate::app::name_checking::tests::{Script as Names, checking, haaland};
    use crate::app::recordings::tests::{Notes, about};
    use crate::app::status::{Status, tests::Silent};
    use crate::app::translation::tests::translating;
    use crate::domain::audio::SAMPLE_RATE;
    use crate::domain::session::{Check, Translation};
    use std::sync::Mutex;

    fn sessions(inputs: Arc<dyn AudioInputs>, recognizer: Arc<dyn Recognizer>) -> Sessions {
        sessions_with(inputs, recognizer, Arc::new(Names::default()))
    }

    fn sessions_with(
        inputs: Arc<dyn AudioInputs>,
        recognizer: Arc<dyn Recognizer>,
        names: Arc<Names>,
    ) -> Sessions {
        let reporter = Status::new(Arc::new(Silent)).1;
        Sessions::new(
            inputs,
            recognizer,
            names,
            reporter,
            Arc::new(Notes::default()),
        )
    }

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
        run_with(sessions, stop_after, None, None).await
    }

    async fn run_with(
        sessions: &Sessions,
        stop_after: Option<u64>,
        names: Option<NameChecking>,
        korean: Option<Translating>,
    ) -> (Vec<State>, Snapshot) {
        let Session {
            stop,
            mut snapshots,
            work,
            rosters: _rosters,
            record: _record,
        } = sessions.start(
            AudioSource::SystemAudio,
            chosen(),
            names,
            korean,
            Arc::default(),
            None,
        );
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
        let sessions = sessions(Arc::new(Input::seconds(2)), Arc::new(script));
        let (states, last) = run(&sessions, Some(5)).await;
        assert_eq!(states[..2], [State::Starting, State::Listening]);
        assert_eq!(states.last(), Some(&State::Ended(Outcome::Stopped)));
        assert_eq!(texts(&last), [("Saka finds Rice", true), ("wide", false)]);
        assert_eq!(last.tail, None);
    }

    #[tokio::test(start_paused = true)]
    async fn the_recognizer_gets_the_settings_chosen_before_start() {
        let script = Arc::new(ready(vec![]));
        let sessions = sessions(Arc::new(Input::seconds(1)), script.clone());
        run(&sessions, Some(2)).await;
        assert_eq!(*script.given.lock().unwrap(), [chosen(), chosen()]);
    }

    #[tokio::test(start_paused = true)]
    async fn a_recording_gets_the_last_captions_after_the_audio() {
        let notes = Arc::new(Notes::default());
        let mut script = ready(vec![reading(1, "Saka finds")]);
        script.last = vec![reading(2, "Saka finds Rice")];
        let sessions = Sessions::new(
            Arc::new(Input::seconds(2)),
            Arc::new(script),
            Arc::new(Names::default()),
            Status::new(Arc::new(Silent)).1,
            notes.clone(),
        );
        let on = Some(Arc::new(about()));
        let source = AudioSource::SystemAudio;
        let session = sessions.start(source, chosen(), None, None, Arc::default(), on);
        let stop = session.stop;
        let stopping = tokio::spawn(async move {
            tokio::time::sleep(Duration::from_secs(5)).await;
            let _ = stop.send(());
        });
        session.work.await;
        stopping.await.unwrap();
        let steps = notes.steps.lock().unwrap();
        assert_eq!(steps[..2], ["begin true", "audio 0"]);
        // “Saka finds” is confirmed, and “Rice” is not.
        assert_eq!(steps[steps.len() - 2..], ["captions 2", "close"]);
        assert!(steps.contains(&"audio 16000".to_owned()));
    }

    #[tokio::test(start_paused = true)]
    async fn stop_during_startup_opens_no_audio() {
        let input = Arc::new(Input::seconds(1));
        let sessions = sessions(input.clone(), Arc::new(Script::default()));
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
            let sessions = sessions(Arc::new(Input::seconds(1)), Arc::new(script));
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
        let sessions = sessions(Arc::new(input), Arc::new(script));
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
        let sessions = sessions(Arc::new(input), Arc::new(ready(vec![])));
        let (states, _) = run(&sessions, None).await;
        assert_eq!(states.last(), Some(&State::Ended(Outcome::Stopped)));
    }

    #[tokio::test(start_paused = true)]
    async fn finishing_has_a_deadline() {
        let mut script = ready(vec![reading(1, "The corner")]);
        script.hangs = true;
        let sessions = sessions(Arc::new(Input::seconds(1)), Arc::new(script));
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
        let sessions = sessions(Arc::new(Input::seconds(2)), Arc::new(script));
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
        let sessions = sessions(Arc::new(Input::seconds(3)), Arc::new(script));
        let (_, last) = run(&sessions, Some(4)).await;
        assert_eq!(texts(&last), [("The corner", false), ("comes in", false)]);
        assert_eq!(last.captions[1].gap_before, Some(1000));
    }

    #[tokio::test(start_paused = true)]
    async fn a_restart_has_a_new_id_and_no_old_captions() {
        let script = ready(vec![reading(1, "Good hands")]);
        let sessions = sessions(Arc::new(Input::seconds(1)), Arc::new(script));
        let (_, first) = run(&sessions, Some(2)).await;
        // The input has no more frames, so the second session hears nothing.
        let (_, second) = run(&sessions, Some(2)).await;
        assert_eq!(first.captions.len(), 1);
        assert!(second.session > first.session && second.captions.is_empty());
    }

    #[tokio::test(start_paused = true)]
    async fn captions_are_the_same_with_name_checking_off_working_or_failing() {
        let mut shown = Vec::new();
        for (names, checks) in [
            (Names::default(), false),
            (Names::default(), true),
            (
                Names {
                    is_missing: true,
                    ..Names::default()
                },
                true,
            ),
            // Slower than everything else in the session.
            (
                Names {
                    loads_in: 50_000,
                    ..Names::default()
                },
                true,
            ),
        ] {
            names
                .replies
                .lock()
                .unwrap()
                .push_back((300, Ok(haaland())));
            let mut script = ready(vec![
                reading(1, "Harland shoots. Over"),
                reading(2, "Harland shoots. Over it goes"),
            ]);
            script.last = vec![reading(3, "Harland shoots. Over it goes now")];
            let input = Arc::new(Input::seconds(2));
            let sessions = sessions_with(input, Arc::new(script), Arc::new(names));
            let began = Instant::now();
            let (states, last) = run_with(&sessions, Some(5), checks.then(checking), None).await;
            shown.push((states, last, began.elapsed()));
        }
        let (states, off, took) = shown[0].clone();
        assert_eq!(off.checks, None);
        for (other_states, other, other_took) in &shown[1..] {
            assert_eq!((other_states, other_took), (&states, &took));
            assert_eq!(other.captions, off.captions);
        }
        let list = |run: usize| shown[run].1.checks.clone().unwrap().list;
        let Check::Corrected(first) = &list(1)[0] else {
            panic!("not corrected")
        };
        assert_eq!(&*first.text, "Haaland shoots.");
        assert_eq!(list(1)[1..], [Check::Kept, Check::NotConfirmed]);
        for run in [2, 3] {
            assert_eq!(list(run)[0], Check::NotChecked);
        }
        assert!(shown[2].1.checks.as_ref().unwrap().model_missing);
    }

    #[tokio::test(start_paused = true)]
    async fn a_check_from_an_earlier_session_never_reaches_the_next_one() {
        let names = Arc::new(Names::default());
        names
            .replies
            .lock()
            .unwrap()
            .push_back((4_000, Ok(haaland())));
        let script = ready(vec![
            reading(1, "Harland shoots. Over"),
            reading(1, "Harland shoots. Over"),
        ]);
        let input = Arc::new(Input::seconds(2));
        let sessions = sessions_with(input, Arc::new(script), names);
        let (_, first) = run_with(&sessions, Some(3), Some(checking()), None).await;
        assert_eq!(first.checks.unwrap().list[0], Check::NotChecked);
        let (_, second) = run_with(&sessions, Some(9), Some(checking()), None).await;
        assert!(second.captions.is_empty() && second.checks.unwrap().list.is_empty());
    }

    #[tokio::test(start_paused = true)]
    async fn captions_are_the_same_with_translation_off_working_or_failing() {
        let mut shown = Vec::new();
        for (texts, mode) in [
            (Names::default(), None),
            (Names::default(), Some(false)),
            (Names::default(), Some(true)),
            (
                Names {
                    is_missing: true,
                    ..Names::default()
                },
                Some(false),
            ),
            // Slower than everything else in the session.
            (
                Names {
                    loads_in: 50_000,
                    ..Names::default()
                },
                Some(true),
            ),
        ] {
            texts
                .replies
                .lock()
                .unwrap()
                .push_back((300, Ok(haaland())));
            let mut script = ready(vec![
                reading(1, "Harland shoots. Over"),
                reading(2, "Harland shoots. Over it goes"),
            ]);
            script.last = vec![reading(3, "Harland shoots. Over it goes now")];
            let (input, texts) = (Arc::new(Input::seconds(2)), Arc::new(texts));
            let sessions = sessions_with(input, Arc::new(script), texts.clone());
            let began = Instant::now();
            let korean = mode.map(translating);
            let (states, last) = run_with(&sessions, Some(5), Some(checking()), korean).await;
            let asked = texts.translated.lock().unwrap();
            let sent = asked.first().map(|question| question.prompt.clone());
            shown.push((states, last, began.elapsed(), sent));
        }
        let (states, off, took, _) = shown[0].clone();
        assert_eq!(off.translations, None);
        for (other_states, other, other_took, _) in &shown[1..] {
            assert_eq!((other_states, other_took), (&states, &took));
            assert_eq!(other.captions, off.captions);
        }
        let list = |run: usize| shown[run].1.translations.clone().unwrap().list;
        let (no, unsure) = (Translation::Unavailable, Translation::NotConfirmed);
        for (run, first) in [(1, "Harland shoots."), (2, "Haaland shoots.")] {
            assert_eq!(
                list(run)[0],
                Translation::Korean(Rules::default().correct_korean("골이 들어갑니다."))
            );
            assert_eq!(list(run).last(), Some(&unsure));
            assert!(shown[run].3.as_ref().unwrap().ends_with(first));
        }
        for run in [3, 4] {
            assert_eq!(list(run)[0], no);
        }
        for run in 1..5 {
            assert!(!list(run).contains(&Translation::Waiting));
        }
        assert!(shown[3].1.translations.as_ref().unwrap().model_missing);
    }

    #[tokio::test(start_paused = true)]
    async fn a_translation_from_an_earlier_session_never_reaches_the_next_one() {
        let texts = Arc::new(Names::default());
        let slow = (4_000, Ok("늦었습니다.".to_owned()));
        texts.korean.lock().unwrap().push_back(slow);
        let script = ready(vec![
            reading(1, "Harland shoots. Over"),
            reading(1, "Harland shoots. Over"),
        ]);
        let input = Arc::new(Input::seconds(2));
        let sessions = sessions_with(input, Arc::new(script), texts.clone());
        let korean = || Some(translating(false));
        let (_, first) = run_with(&sessions, Some(3), None, korean()).await;
        let first = first.translations.unwrap().list;
        assert_eq!(first[0], Translation::Unavailable);
        let (_, second) = run_with(&sessions, Some(9), None, korean()).await;
        assert!(second.translations.unwrap().list.is_empty());
        assert_eq!(texts.translated.lock().unwrap().len(), 1);
    }
}
