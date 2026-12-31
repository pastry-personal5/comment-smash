//! What a session is doing and what the viewer sees of it.

use serde::{Deserialize, Serialize};

use super::captions::{Caption, Tail};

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

/// Everything the panels need, so the UI can skip to the newest one.
#[derive(Debug, Clone, PartialEq)]
pub struct Snapshot {
    pub session: u64,
    pub state: State,
    pub source: AudioSource,
    pub captions: Vec<Caption>,
    pub tail: Option<Tail>,
}
