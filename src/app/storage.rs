//! What can go wrong with the saved data.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lost {
    /// Settings, auto-correction entries and squads.
    Everything,
    Settings,
    Corrections,
}

/// A file that could not be read, and was renamed so that it is never overwritten.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SetAside {
    pub lost: Lost,
    /// The new name, without its folder.
    pub file: String,
}
