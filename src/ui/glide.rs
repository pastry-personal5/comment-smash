//! A caption panel's scroll in progress.

use std::time::{Duration, Instant};

const LASTS: Duration = Duration::from_millis(150);

#[derive(Debug, Clone)]
pub struct Glide {
    from: f32,
    target: f32,
    began: Instant,
    /// Every offset the panel was put at. Any other one is the viewer's.
    sent: Vec<f32>,
}

impl Glide {
    pub fn new(from: f32, target: f32, now: Instant) -> Self {
        Self {
            from,
            target,
            began: now,
            sent: vec![from],
        }
    }

    pub fn last(&self) -> f32 {
        self.sent.last().copied().unwrap_or(self.from)
    }

    pub fn has_sent(&self, offset: f32) -> bool {
        self.sent.iter().any(|sent| (sent - offset).abs() < 0.1)
    }

    /// Goes on from here to another target, if it is another one.
    pub fn aim(&mut self, target: f32, now: Instant) {
        if (target - self.target).abs() >= 1.0 {
            self.from = self.last();
            self.target = target;
            self.began = now;
        }
    }

    /// The offset for this moment, and whether it is the last one. It depends only on the time,
    /// because every open window adds frames.
    pub fn step(&mut self, now: Instant) -> (f32, bool) {
        let passed = now.saturating_duration_since(self.began);
        let left = 1.0 - (passed.as_secs_f32() / LASTS.as_secs_f32()).min(1.0);
        // Slows down towards the end.
        let offset = self.target + (self.from - self.target) * left.powi(3);
        self.sent.push(offset);
        (offset, left == 0.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const STEP: Duration = Duration::from_millis(30);

    #[test]
    fn a_scroll_ends_at_its_target_in_time() {
        let start = Instant::now();
        let mut glide = Glide::new(100.0, 40.0, start);
        assert_eq!(glide.step(start), (100.0, false));
        let mut before = 100.0;
        for frame in 1..5 {
            let (offset, is_done) = glide.step(start + STEP * frame);
            assert!(offset < before && offset > 40.0 && !is_done);
            before = offset;
        }
        assert_eq!(glide.step(start + LASTS), (40.0, true));
        assert!(LASTS <= Duration::from_millis(200));
        // A frame that was asked for before the scroll began.
        let mut glide = Glide::new(0.0, 40.0, start + STEP);
        assert_eq!(glide.step(start), (0.0, false));
    }

    #[test]
    fn a_new_target_continues_from_the_same_place() {
        let start = Instant::now();
        let mut glide = Glide::new(0.0, 100.0, start);
        let (offset, _) = glide.step(start + STEP);
        glide.aim(200.0, start + STEP);
        assert!((glide.step(start + STEP).0 - offset).abs() < 0.01);
        // The same target again does not start over.
        glide.aim(200.0, start + LASTS);
        assert_eq!(glide.step(start + STEP + LASTS), (200.0, true));
        assert!(glide.has_sent(offset) && !glide.has_sent(offset + 1.0));
    }
}
