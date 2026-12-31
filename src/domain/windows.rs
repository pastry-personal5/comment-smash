//! Decides which stretches of audio to recognize, and which were never recognized.
//!
//! One window is recognized at a time. While it runs, a newer window replaces the one waiting,
//! so recognition never falls behind.

use std::collections::VecDeque;

use super::audio::Interval;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Window {
    pub interval: Interval,
    pub samples: Vec<i16>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Step {
    Recognize(Window),
    /// Audio that arrived but was never recognized.
    Missed(Interval),
    /// Audio that never arrived.
    Gap(Interval),
}

#[derive(Debug)]
enum Queued {
    Window(Window),
    /// The last window before a gap or Stop, which newer windows do not replace.
    LastWindow(Window),
    SegmentEnd(u64),
    Gap(Interval),
}

#[derive(Debug)]
pub struct Windows {
    length: u64,
    every: u64,
    /// The newest audio of the current segment, up to one window. It ends at `end`.
    recent: VecDeque<i16>,
    /// A segment is audio without a gap.
    segment: u64,
    end: u64,
    last_due: u64,
    queue: VecDeque<Queued>,
    /// Audio before this was recognized or reported as missed.
    covered: u64,
    /// The newest window sent, unless it failed.
    sent: Option<Interval>,
}

impl Windows {
    pub fn new(length: u64, every: u64) -> Self {
        Self {
            length,
            every,
            recent: VecDeque::new(),
            segment: 0,
            end: 0,
            last_due: 0,
            queue: VecDeque::new(),
            covered: 0,
            sent: None,
        }
    }

    /// The position up to which audio has arrived.
    pub fn end(&self) -> u64 {
        self.end
    }

    pub fn push(&mut self, start: u64, samples: &[i16]) {
        if self.end == 0 {
            // Nothing was missed before the first audio.
            (self.segment, self.end, self.last_due, self.covered) = (start, start, start, start);
        } else if start > self.end {
            self.gap(Interval::new(self.end, start));
        }
        self.recent.extend(samples);
        let extra = self.recent.len().saturating_sub(self.length as usize);
        self.recent.drain(..extra);
        self.end += samples.len() as u64;
        let due = (self.end - self.last_due) / self.every;
        if due > 0 {
            self.last_due += due * self.every;
            let window = self.newest();
            self.replace_waiting(Queued::Window(window));
        }
    }

    pub fn gap(&mut self, interval: Interval) {
        // Only the newest ending waits. Audio of an older one is then reported as missed.
        self.queue
            .retain(|queued| !matches!(queued, Queued::LastWindow(_)));
        self.finish();
        self.queue.push_back(Queued::Gap(interval));
        self.recent.clear();
        self.segment = interval.end;
        self.end = interval.end;
        self.last_due = interval.end;
    }

    /// Ends the current segment, with one last window if its newest audio was not sent yet.
    pub fn finish(&mut self) {
        if self.end == self.segment {
            return;
        }
        let window = self.newest();
        if self.sent == Some(window.interval) {
            self.drop_waiting();
        } else {
            self.replace_waiting(Queued::LastWindow(window));
        }
        self.queue.push_back(Queued::SegmentEnd(self.end));
    }

    /// What to do now. Call only while nothing is being recognized.
    pub fn next(&mut self) -> Option<Step> {
        loop {
            match self.queue.pop_front()? {
                Queued::Window(window) | Queued::LastWindow(window) => {
                    self.sent = Some(window.interval);
                    return Some(Step::Recognize(window));
                }
                Queued::SegmentEnd(end) => {
                    if let Some(missed) = self.cover(Interval::new(end, end)) {
                        return Some(Step::Missed(missed));
                    }
                }
                Queued::Gap(interval) => {
                    self.covered = interval.end;
                    return Some(Step::Gap(interval));
                }
            }
        }
    }

    /// Records that a window was recognized, even if it held no words. Returns the audio before
    /// it that no window covered.
    pub fn recognized(&mut self, interval: Interval) -> Option<Interval> {
        self.cover(interval)
    }

    /// Records that a window failed, so its audio still needs another one.
    pub fn failed(&mut self) {
        self.sent = None;
    }

    fn cover(&mut self, interval: Interval) -> Option<Interval> {
        let missed =
            (interval.start > self.covered).then(|| Interval::new(self.covered, interval.start));
        self.covered = self.covered.max(interval.end);
        missed
    }

    fn newest(&self) -> Window {
        Window {
            interval: Interval::new(self.end - self.recent.len() as u64, self.end),
            samples: self.recent.iter().copied().collect(),
        }
    }

    fn drop_waiting(&mut self) {
        if matches!(self.queue.back(), Some(Queued::Window(_))) {
            self.queue.pop_back();
        }
    }

    fn replace_waiting(&mut self, window: Queued) {
        self.drop_waiting();
        self.queue.push_back(window);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // One sample stands for a second here.
    fn windows() -> Windows {
        Windows::new(6, 1)
    }

    fn hear(windows: &mut Windows, start: u64, end: u64) {
        for second in start..end {
            windows.push(second, &[second as i16]);
        }
    }

    fn span(start: u64, end: u64) -> Interval {
        Interval::new(start, end)
    }

    fn sent(windows: &mut Windows) -> Interval {
        match windows.next() {
            Some(Step::Recognize(window)) => {
                let samples: Vec<_> = (window.interval.start..window.interval.end)
                    .map(|second| second as i16)
                    .collect();
                assert_eq!(window.samples, samples);
                window.interval
            }
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn windows_grow_and_then_slide() {
        let mut windows = windows();
        for (end, expected) in [(1, span(0, 1)), (2, span(0, 2))] {
            hear(&mut windows, end - 1, end);
            assert_eq!(sent(&mut windows), expected);
            assert_eq!(windows.recognized(expected), None);
        }
        hear(&mut windows, 2, 9);
        assert_eq!(sent(&mut windows), span(3, 9));
        assert_eq!(windows.next(), None);
    }

    #[test]
    fn a_quiet_start_is_not_missed() {
        let mut windows = windows();
        hear(&mut windows, 40, 41);
        assert_eq!(sent(&mut windows), span(40, 41));
        assert_eq!(windows.recognized(span(40, 41)), None);
        assert_eq!(windows.next(), None);
    }

    #[test]
    fn a_newer_window_replaces_the_waiting_one() {
        let mut windows = windows();
        hear(&mut windows, 0, 1);
        let first = sent(&mut windows);
        hear(&mut windows, 1, 6);
        assert_eq!(windows.recognized(first), None);
        // The replaced windows are fully covered by this one, so nothing was missed.
        let second = sent(&mut windows);
        assert_eq!(second, span(0, 6));
        assert_eq!(windows.recognized(second), None);
        assert_eq!(windows.next(), None);
    }

    #[test]
    fn audio_that_no_window_covered_is_missed() {
        let mut windows = windows();
        hear(&mut windows, 0, 1);
        let slow = sent(&mut windows);
        hear(&mut windows, 1, 10);
        windows.recognized(slow);
        let next = sent(&mut windows);
        assert_eq!(next, span(4, 10));
        assert_eq!(windows.recognized(next), Some(span(1, 4)));
    }

    #[test]
    fn a_failed_window_is_covered_by_the_next_one() {
        let mut windows = windows();
        hear(&mut windows, 0, 1);
        sent(&mut windows);
        windows.failed();
        hear(&mut windows, 1, 2);
        let next = sent(&mut windows);
        assert_eq!(windows.recognized(next), None);
    }

    #[test]
    fn a_gap_ends_a_segment_and_keeps_its_last_window() {
        let mut windows = Windows::new(6, 2);
        windows.push(0, &[0, 1]);
        let first = sent(&mut windows);
        windows.push(2, &[2]);
        // The jump in position is the gap.
        windows.push(5, &[5, 6]);
        windows.recognized(first);
        let last = sent(&mut windows);
        assert_eq!(last, span(0, 3));
        assert_eq!(windows.recognized(last), None);
        assert_eq!(windows.next(), Some(Step::Gap(span(3, 5))));
        assert_eq!(sent(&mut windows), span(5, 7));
    }

    #[test]
    fn many_gaps_during_a_slow_request_leave_one_window_waiting() {
        let mut windows = windows();
        hear(&mut windows, 0, 1);
        let slow = sent(&mut windows);
        hear(&mut windows, 2, 3);
        hear(&mut windows, 4, 5);
        hear(&mut windows, 6, 7);
        windows.recognized(slow);
        let mut steps = Vec::new();
        while let Some(step) = windows.next() {
            if let Step::Recognize(window) = &step {
                windows.recognized(window.interval);
            }
            steps.push(match step {
                Step::Recognize(window) => (true, window.interval),
                Step::Missed(interval) | Step::Gap(interval) => (false, interval),
            });
        }
        assert_eq!(
            steps,
            [
                (false, span(1, 2)),
                (false, span(2, 3)),
                (false, span(3, 4)),
                (true, span(4, 5)),
                (false, span(5, 6)),
                (true, span(6, 7)),
            ]
        );
    }

    #[test]
    fn finishing_sends_one_last_window_unless_it_was_already_sent() {
        let mut windows = Windows::new(6, 2);
        windows.push(0, &[0, 1, 2]);
        let first = sent(&mut windows);
        windows.recognized(first);
        windows.finish();
        assert_eq!(windows.next(), None);

        windows.push(3, &[3]);
        windows.push(4, &[4]);
        windows.finish();
        let last = sent(&mut windows);
        assert_eq!(last, span(0, 5));
        windows.failed();
        assert_eq!(windows.next(), Some(Step::Missed(span(3, 5))));
    }
}
