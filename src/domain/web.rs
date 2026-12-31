//! What every web source has in common.

/// Why a web source gave no answer. It never holds text from a library, a reply or an address.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WebFailure {
    /// There is no key, so nothing was sent.
    NotConfigured,
    KeyRefused,
    QuotaUsedUp,
    Unreachable,
    TimedOut,
    /// The source asked us to wait.
    Busy,
    Unusable,
}

impl WebFailure {
    /// Whether another request now would fail in the same way.
    pub fn is_lasting(self) -> bool {
        matches!(
            self,
            Self::NotConfigured | Self::KeyRefused | Self::QuotaUsedUp
        )
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum WebSource {
    Highlightly,
    Guardian,
    Wikipedia,
}

impl WebSource {
    pub fn name(self) -> &'static str {
        match self {
            Self::Highlightly => "Highlightly",
            Self::Guardian => "The Guardian",
            Self::Wikipedia => "Wikipedia",
        }
    }
}

/// Today's use of a source, as its last reply gave it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Quota {
    pub used: u32,
    pub limit: u32,
}
