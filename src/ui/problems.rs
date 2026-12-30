//! The counts and list of recent problems on the Status screen.

use std::collections::VecDeque;

const MOST_LINES: usize = 200;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Failed,
    MissedAudio,
    NotChecked,
    NoKorean,
}

impl Kind {
    pub const ALL: [(Self, &'static str); 4] = [
        (Self::Failed, "Failed"),
        (Self::MissedAudio, "Missed audio"),
        (Self::NotChecked, "Not checked"),
        (Self::NoKorean, "No Korean"),
    ];
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Problem {
    /// Seconds since midnight.
    pub at: u32,
    pub source: &'static str,
    pub message: &'static str,
    pub times: u32,
}

#[derive(Debug, Default)]
pub struct Problems {
    /// Newest first.
    pub list: VecDeque<Problem>,
    pub new: u32,
    pub cleared: bool,
    // shortcut: counts everything since launch, use a 15-minute window with the status service.
    counts: [u32; 4],
}

impl Problems {
    pub fn count(&self, kind: Kind) -> u32 {
        self.counts[kind as usize]
    }

    pub fn record(&mut self, kind: Kind, at: u32, source: &'static str, message: &'static str) {
        self.counts[kind as usize] += 1;
        self.new += 1;
        if let Some(latest) = self.list.front_mut()
            && (latest.source, latest.message) == (source, message)
        {
            latest.at = at;
            latest.times += 1;
            return;
        }
        self.list.push_front(Problem {
            at,
            source,
            message,
            times: 1,
        });
        self.list.truncate(MOST_LINES);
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

    #[test]
    fn repeats_share_a_line_and_clear_keeps_the_counts() {
        let mut problems = Problems::default();
        problems.record(Kind::Failed, 10, "Highlightly", "Could not update.");
        problems.record(Kind::Failed, 20, "Highlightly", "Could not update.");
        problems.record(Kind::MissedAudio, 30, "Audio source", "Gap of 1.2 s.");
        assert_eq!(problems.list.len(), 2);
        assert_eq!((problems.list[1].times, problems.list[1].at), (2, 20));
        assert_eq!(problems.new, 3);
        problems.clear();
        assert!(problems.list.is_empty());
        assert_eq!((problems.new, problems.count(Kind::Failed)), (0, 2));
    }

    #[test]
    fn the_list_keeps_the_latest_200_lines() {
        let mut problems = Problems::default();
        for at in 0..300 {
            let source = if at % 2 == 0 { "A" } else { "B" };
            problems.record(Kind::Failed, at, source, "x");
        }
        assert_eq!(problems.list.len(), 200);
        assert_eq!(problems.list[0].at, 299);
    }
}
