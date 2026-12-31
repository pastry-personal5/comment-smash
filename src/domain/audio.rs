//! Audio as every source delivers it: 16 kHz mono PCM16, placed by sample position.

pub const SAMPLE_RATE: u64 = 16_000;

/// Samples from `start` up to but not including `end`, counted from the start of the session.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Interval {
    pub start: u64,
    pub end: u64,
}

impl Interval {
    pub fn new(start: u64, end: u64) -> Self {
        debug_assert!(start <= end);
        Self { start, end }
    }

    pub fn samples(self) -> u64 {
        self.end - self.start
    }

    pub fn millis(self) -> u64 {
        self.samples() * 1000 / SAMPLE_RATE
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Audio {
    Frame {
        start: u64,
        samples: Vec<i16>,
    },
    /// Audio the source could not deliver.
    Gap(Interval),
}

impl Audio {
    pub fn interval(&self) -> Interval {
        match self {
            Self::Frame { start, samples } => Interval::new(*start, start + samples.len() as u64),
            Self::Gap(interval) => *interval,
        }
    }
}
