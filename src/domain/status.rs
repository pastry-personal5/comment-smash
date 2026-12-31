//! Averages, counts and the list of recent problems. Every method takes the time as an input.

use std::collections::VecDeque;
use std::time::Duration;

use super::web::{WebFailure, WebSource};

const KEEP: Duration = Duration::from_secs(15 * 60);
const MOST_LINES: usize = 200;

/// What the requests to a model are for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Feature {
    Transcription,
    NameChecking,
    Translation,
}

/// One completed request to a model.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Response {
    took: Duration,
    /// Seconds of audio, or tokens.
    amount: f32,
    /// How long the model worked on them.
    work: Duration,
}

impl Response {
    pub fn audio(took: Duration, audio: Duration) -> Self {
        Self {
            took,
            amount: audio.as_secs_f32(),
            work: took,
        }
    }

    pub fn text(took: Duration, tokens: u32, generating: Duration) -> Self {
        Self {
            took,
            // Without a time, the tokens would make the others look faster.
            amount: if generating.is_zero() {
                0.0
            } else {
                tokens as f32
            },
            work: generating,
        }
    }
}

/// Completed requests of the last 15 minutes, oldest first.
#[derive(Debug, Default)]
pub struct Responses(VecDeque<(Duration, Response)>);

impl Responses {
    pub fn add(&mut self, now: Duration, response: Response) {
        self.0.push_back((now, response));
        self.expire(now);
    }

    pub fn latest(&self) -> Option<Duration> {
        self.0.back().map(|(_, response)| response.took)
    }

    pub fn average(&self, now: Duration, period: Duration) -> Option<Duration> {
        let (count, total) = self
            .within(now, period)
            .fold((0, Duration::ZERO), |(count, total), response| {
                (count + 1, total + response.took)
            });
        (count > 0).then(|| total / count)
    }

    /// Seconds of audio, or tokens, for each second of work.
    pub fn speed(&self, now: Duration, period: Duration) -> Option<f32> {
        let (amount, work) = self
            .within(now, period)
            .fold((0.0, Duration::ZERO), |(amount, work), response| {
                (amount + response.amount, work + response.work)
            });
        (!work.is_zero()).then(|| amount / work.as_secs_f32())
    }

    pub fn expire(&mut self, now: Duration) {
        while self.0.front().is_some_and(|(at, _)| *at + KEEP < now) {
            self.0.pop_front();
        }
    }

    fn within(&self, now: Duration, period: Duration) -> impl Iterator<Item = &Response> {
        self.0
            .iter()
            .rev()
            .take_while(move |(at, _)| *at + period >= now)
            .map(|(_, response)| response)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Failed,
    MissedAudio,
    NotChecked,
    NoKorean,
}

/// What went wrong. It never holds text from a library, a reply or an address.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Problem {
    /// The audio source delivered nothing for a while.
    AudioGap(Duration),
    /// Audio arrived but was never transcribed.
    NotTranscribed(Duration),
    TranscriptionFailed(RequestFailure),
    /// The first request, which loads the model.
    NameCheckingNotReady(RequestFailure),
    NameCheckFailed(RequestFailure),
    /// A caption was given up on, because checks took too long.
    NameChecksBehind,
    /// The first request, which loads the model.
    TranslationNotReady(RequestFailure),
    TranslationFailed(RequestFailure),
    /// The Korean was not shown, because it failed a check.
    TranslationRejected,
    /// A caption was given up on, because translations took too long.
    TranslationsBehind,
    /// After correction needs a finished name check.
    TranslationUnchecked,
    WebFailed(WebSource, WebFailure),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RequestFailure {
    Unreachable,
    KeyRefused,
    ModelMissing,
    TimedOut,
    /// The reply was too long.
    Suppressed,
    Unusable,
}

impl Problem {
    /// The counts it adds to.
    pub fn kinds(self) -> &'static [Kind] {
        match self {
            Self::AudioGap(_) | Self::NotTranscribed(_) => &[Kind::MissedAudio],
            Self::TranscriptionFailed(_)
            | Self::NameCheckingNotReady(_)
            | Self::TranslationNotReady(_)
            | Self::WebFailed(..) => &[Kind::Failed],
            Self::NameCheckFailed(_) => &[Kind::Failed, Kind::NotChecked],
            Self::NameChecksBehind => &[Kind::NotChecked],
            Self::TranslationFailed(_) | Self::TranslationRejected => {
                &[Kind::Failed, Kind::NoKorean]
            }
            Self::TranslationsBehind | Self::TranslationUnchecked => &[Kind::NoKorean],
        }
    }

    /// Both as one, if they are the same problem.
    fn merged(self, other: Self) -> Option<Self> {
        match (self, other) {
            (Self::AudioGap(a), Self::AudioGap(b)) => Some(Self::AudioGap(a + b)),
            (Self::NotTranscribed(a), Self::NotTranscribed(b)) => Some(Self::NotTranscribed(a + b)),
            _ => (self == other).then_some(self),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Line {
    /// The time of the latest one, in seconds since 1970.
    pub at: u64,
    pub problem: Problem,
    pub times: u32,
}

#[derive(Debug, Default)]
pub struct Problems {
    /// Newest first.
    pub list: VecDeque<Line>,
    pub new: u32,
    /// Lines since launch.
    pub added: u64,
    pub cleared: bool,
    recent: VecDeque<(Duration, Kind)>,
}

impl Problems {
    /// `now` is on the same clock as the other methods, and `at` is the time of day.
    pub fn record(&mut self, now: Duration, at: u64, problem: Problem) {
        let kinds = problem.kinds().iter();
        self.recent.extend(kinds.map(|kind| (now, *kind)));
        self.expire(now);
        self.new += 1;
        if let Some(latest) = self.list.front_mut()
            && let Some(merged) = latest.problem.merged(problem)
        {
            *latest = Line {
                at,
                problem: merged,
                times: latest.times + 1,
            };
            return;
        }
        self.added += 1;
        self.list.push_front(Line {
            at,
            problem,
            times: 1,
        });
        self.list.truncate(MOST_LINES);
    }

    /// A number that stays with a line while others come and go.
    pub fn number(&self, index: usize) -> u64 {
        self.added - index as u64
    }

    /// How many there were in the last 15 minutes, as of the last `expire`.
    pub fn count(&self, kind: Kind) -> usize {
        self.recent.iter().filter(|(_, k)| *k == kind).count()
    }

    pub fn expire(&mut self, now: Duration) {
        while self.recent.front().is_some_and(|(at, _)| *at + KEEP < now) {
            self.recent.pop_front();
        }
    }

    /// Empties the list. The counts are measurements, so they stay.
    pub fn clear(&mut self) {
        self.list.clear();
        self.new = 0;
        self.cleared = true;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MINUTE: Duration = Duration::from_secs(60);

    fn response(took: u64) -> Response {
        Response::audio(Duration::from_millis(took), Duration::from_secs(6))
    }

    #[test]
    fn averages_cover_only_their_period() {
        let mut responses = Responses::default();
        assert_eq!(responses.latest(), None);
        assert_eq!(responses.average(MINUTE, MINUTE), None);
        assert_eq!(responses.speed(MINUTE, MINUTE), None);
        responses.add(MINUTE, response(400));
        responses.add(MINUTE * 3, response(200));
        responses.add(MINUTE * 3, response(100));
        let now = MINUTE * 3 + MINUTE / 2;
        let average = |period| responses.average(now, period).unwrap().as_millis();
        assert_eq!((average(MINUTE), average(MINUTE * 3)), (150, 233));
        assert_eq!(responses.latest(), Some(Duration::from_millis(100)));
        // 12 seconds of audio in 0.3 seconds, not the mean of 30 and 60.
        assert_eq!(responses.speed(now, MINUTE).unwrap().round(), 40.0);
        responses.expire(MINUTE * 17);
        assert_eq!(responses.0.len(), 2);
        responses.expire(MINUTE * 19);
        assert_eq!(responses.latest(), None);
    }

    #[test]
    fn tokens_are_compared_with_the_time_the_model_wrote() {
        let mut responses = Responses::default();
        let second = Duration::from_secs(1);
        responses.add(MINUTE, Response::text(second, 10, Duration::ZERO));
        assert_eq!(responses.speed(MINUTE, MINUTE), None);
        responses.add(MINUTE, Response::text(second, 30, second / 2));
        assert_eq!(responses.speed(MINUTE, MINUTE), Some(60.0));
        assert_eq!(responses.average(MINUTE, MINUTE), Some(second));
    }

    #[test]
    fn repeats_share_a_line_and_clear_keeps_the_counts() {
        let mut problems = Problems::default();
        let failed = Problem::TranscriptionFailed(RequestFailure::TimedOut);
        let missed = |millis| Problem::NotTranscribed(Duration::from_millis(millis));
        problems.record(MINUTE, 10, failed);
        problems.record(MINUTE, 20, failed);
        problems.record(MINUTE, 30, missed(1200));
        problems.record(MINUTE * 2, 40, missed(800));
        problems.record(MINUTE * 2, 50, Problem::AudioGap(MINUTE));
        let lines: Vec<_> = problems.list.iter().map(|l| (l.at, l.times)).collect();
        assert_eq!(lines, [(50, 1), (40, 2), (20, 2)]);
        assert_eq!(problems.list[1].problem, missed(2000));
        assert_eq!(problems.new, 5);
        problems.clear();
        assert!(problems.list.is_empty() && problems.new == 0);
        assert_eq!(problems.count(Kind::Failed), 2);
        assert_eq!(problems.count(Kind::MissedAudio), 3);
        problems.expire(MINUTE * 17 - Duration::from_secs(1));
        assert_eq!(problems.count(Kind::Failed), 0);
        assert_eq!(problems.count(Kind::MissedAudio), 2);
    }

    #[test]
    fn the_list_keeps_the_latest_200_lines() {
        let mut problems = Problems::default();
        for at in 0..300 {
            let failure = if at % 2 == 0 {
                RequestFailure::TimedOut
            } else {
                RequestFailure::Unusable
            };
            problems.record(MINUTE, at, Problem::TranscriptionFailed(failure));
        }
        assert_eq!((problems.list.len(), problems.list[0].at), (200, 299));
    }
}
