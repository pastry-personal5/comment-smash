//! What a session is doing and what the viewer sees of it.

use serde::{Deserialize, Serialize};

use super::captions::{Caption, Tail};
use super::names::Corrected;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AudioSource {
    SystemAudio,
    Microphone,
}

/// Why a session could not start or continue.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Failure {
    AudioPermission,
    NoAudioDevice,
    /// System audio cannot be read from a device that also has an input.
    DeviceNotOutputOnly,
    AudioFormat,
    AudioLost,
    ServiceUnreachable,
    KeyRefused,
    ModelMissing,
    /// The service answers, but recognition keeps failing.
    RecognitionFailing,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    Stopped,
    /// Stopped before it started listening.
    Cancelled,
    /// Stopped, but the last seconds could not be captioned.
    Incomplete,
    Interrupted(Failure),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    Starting,
    Listening,
    Finishing,
    Ended(Outcome),
}

/// What name checking did with one caption.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Check {
    Waiting,
    /// The original English stays.
    Kept,
    Corrected(Corrected),
    /// It could not be completed.
    NotChecked,
    /// Only confirmed captions are checked.
    NotConfirmed,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Checks {
    /// One for each caption, in the same order.
    pub list: Vec<Check>,
    /// The viewer's own corrections, for as many captions. They stay whatever the check does.
    pub fixes: Vec<Option<Corrected>>,
    /// The newest request found no such model.
    pub model_missing: bool,
}

impl Checks {
    /// The corrected English of a caption, if anything changed it.
    pub fn corrected(&self, index: usize) -> Option<&Corrected> {
        match self.list.get(index)? {
            // It includes the viewer's.
            Check::Corrected(corrected) => Some(corrected),
            _ => self.fix(index),
        }
    }

    pub fn fix(&self, index: usize) -> Option<&Corrected> {
        self.fixes.get(index)?.as_ref()
    }
}

/// The Korean of one caption.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Translation {
    Waiting,
    /// With the words that the viewer's entries replaced.
    Korean(Corrected),
    /// It failed, came too late, or failed a check.
    Unavailable,
    /// Only confirmed captions are translated.
    NotConfirmed,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Translations {
    /// One for each caption, in the same order.
    pub list: Vec<Translation>,
    /// The newest request found no such model.
    pub model_missing: bool,
}

/// Everything the panels need, so the UI can skip to the newest one.
#[derive(Debug, Clone, PartialEq)]
pub struct Snapshot {
    pub session: u64,
    pub state: State,
    pub source: AudioSource,
    pub captions: Vec<Caption>,
    pub tail: Option<Tail>,
    /// `None` if this session does not check names.
    pub checks: Option<Checks>,
    /// `None` if this session does not translate.
    pub translations: Option<Translations>,
}
