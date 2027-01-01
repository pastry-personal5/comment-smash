//! Collects measurements and problems for the Status screen.

use std::collections::HashMap;
use std::sync::Arc;
use std::sync::mpsc::{Receiver, SyncSender, sync_channel};
use std::time::{Duration, Instant, SystemTime};

use super::connection::Key;
use super::session::Pending;
use super::settings::Address;
use crate::domain::session::Failure;
use crate::domain::status::{Feature, Problem, Problems, RequestFailure, Response, Responses};
use crate::domain::web::{Quota, WebSource};

/// Several minutes of reports, in case the UI is busy.
const WAITING: usize = 1024;

enum Report {
    Response(Feature, Response),
    Problem(Problem),
    Quota(WebSource, Quota),
    WikipediaRequest,
}

/// Sends measurements without ever waiting. They are dropped if too many are unread.
#[derive(Clone)]
pub struct Reporter(SyncSender<(Instant, SystemTime, Report)>);

impl Reporter {
    pub fn response(&self, feature: Feature, response: Response) {
        self.send(Report::Response(feature, response));
    }

    pub fn problem(&self, problem: Problem) {
        self.send(Report::Problem(problem));
    }

    pub fn quota(&self, source: WebSource, quota: Quota) {
        self.send(Report::Quota(source, quota));
    }

    /// Call for each one sent, because Wikipedia does not count them for us.
    pub fn wikipedia_request(&self) {
        self.send(Report::WikipediaRequest);
    }

    fn send(&self, report: Report) {
        let _ = self.0.try_send((Instant::now(), SystemTime::now(), report));
    }
}

/// What the model service says about itself.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ServiceStatus {
    pub version: String,
    pub models_loaded: u32,
    pub memory_used: u64,
    /// `None` if there is no limit.
    pub memory_max: Option<u64>,
}

pub trait ModelService: Send + Sync {
    fn status(&self) -> Pending<Result<ServiceStatus, Failure>>;

    /// The models that can transcribe. Asking also proves that the address and key work.
    fn speech_models(&self) -> Pending<Result<Vec<String>, RequestFailure>>;

    /// The models that can be asked questions, and maybe some that cannot.
    fn text_models(&self) -> Pending<Result<Vec<String>, RequestFailure>>;

    /// Uses this address and key from the next request on.
    fn connect(&self, address: Address, key: Option<&Key>);
}

pub struct Status {
    began: Instant,
    reports: Receiver<(Instant, SystemTime, Report)>,
    pub transcription: Responses,
    pub names: Responses,
    pub translation: Responses,
    pub problems: Problems,
    /// The newest report of each source, with its time in seconds since 1970.
    quotas: HashMap<WebSource, (u64, Quota)>,
    /// Sent since launch.
    pub wikipedia_requests: u32,
    pub service: Arc<dyn ModelService>,
}

impl Status {
    pub fn new(service: Arc<dyn ModelService>) -> (Self, Reporter) {
        let (sender, reports) = sync_channel(WAITING);
        let status = Self {
            began: Instant::now(),
            reports,
            transcription: Responses::default(),
            names: Responses::default(),
            translation: Responses::default(),
            problems: Problems::default(),
            quotas: HashMap::new(),
            wikipedia_requests: 0,
            service,
        };
        (status, Reporter(sender))
    }

    /// Forgets how fast a feature was, because another model does it now.
    pub fn model_changed(&mut self, feature: Feature) {
        self.collect();
        *self.responses(feature) = Responses::default();
    }

    fn responses(&mut self, feature: Feature) -> &mut Responses {
        match feature {
            Feature::Transcription => &mut self.transcription,
            Feature::NameChecking => &mut self.names,
            Feature::Translation => &mut self.translation,
        }
    }

    /// Today's use of a web source, and when it said so.
    pub fn quota(&self, source: WebSource) -> Option<(u64, Quota)> {
        self.quotas.get(&source).copied()
    }

    /// Time on the clock that the averages use.
    pub fn now(&self) -> Duration {
        self.began.elapsed()
    }

    /// Takes in what was reported since the last call.
    pub fn collect(&mut self) {
        while let Ok((when, wall, report)) = self.reports.try_recv() {
            let now = when.saturating_duration_since(self.began);
            let at = wall.duration_since(SystemTime::UNIX_EPOCH);
            let at = at.unwrap_or_default().as_secs();
            match report {
                Report::Response(feature, response) => {
                    self.responses(feature).add(now, response);
                }
                Report::Problem(problem) => self.problems.record(now, at, problem),
                Report::Quota(source, quota) => _ = self.quotas.insert(source, (at, quota)),
                Report::WikipediaRequest => self.wikipedia_requests += 1,
            }
        }
        let now = self.now();
        self.transcription.expire(now);
        self.names.expire(now);
        self.translation.expire(now);
        self.problems.expire(now);
    }
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use crate::domain::status::Kind;

    pub struct Silent;

    impl ModelService for Silent {
        fn status(&self) -> Pending<Result<ServiceStatus, Failure>> {
            Box::pin(std::future::pending())
        }

        fn speech_models(&self) -> Pending<Result<Vec<String>, RequestFailure>> {
            Box::pin(std::future::pending())
        }

        fn text_models(&self) -> Pending<Result<Vec<String>, RequestFailure>> {
            Box::pin(std::future::pending())
        }

        fn connect(&self, _: Address, _: Option<&Key>) {}
    }

    #[test]
    fn another_model_starts_new_averages() {
        let (mut status, reporter) = Status::new(Arc::new(Silent));
        let took = Duration::from_millis(200);
        let response = Response::audio(took, Duration::from_secs(6));
        reporter.response(Feature::NameChecking, response);
        reporter.response(Feature::Transcription, response);
        status.collect();
        // This one was not taken in yet, and is from the old model too.
        reporter.response(Feature::Transcription, response);
        status.model_changed(Feature::Transcription);
        status.collect();
        assert_eq!(status.transcription.latest(), None);
        assert_eq!(status.names.latest(), Some(took));
    }

    #[test]
    fn too_many_reports_are_dropped_without_waiting() {
        let (mut status, reporter) = Status::new(Arc::new(Silent));
        for _ in 0..WAITING + 50 {
            reporter.problem(Problem::AudioGap(Duration::from_secs(1)));
        }
        status.collect();
        assert_eq!(status.problems.count(Kind::MissedAudio), WAITING);
        assert_eq!(status.problems.list.len(), 1);
        let took = Duration::from_millis(200);
        let response = Response::audio(took, Duration::from_secs(6));
        reporter.response(Feature::Transcription, response);
        status.collect();
        assert_eq!(status.transcription.latest(), Some(took));
        drop(status);
        // The app is closing, and this must not fail.
        reporter.problem(Problem::AudioGap(Duration::ZERO));
    }
}
