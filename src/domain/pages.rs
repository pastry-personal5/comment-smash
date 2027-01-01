//! When the caption panels clear their old captions, and which captions each of them still shows.

use std::ops::Range;

use super::audio::SAMPLE_RATE;

/// The captions in pages. A page that has begun never moves, even if the live text is revised.
#[derive(Debug, Default)]
pub struct Pages {
    /// Seconds of audio in a page. `None` never clears.
    every: Option<u32>,
    /// The first caption of each page after the first one, and when that page began.
    begun: Vec<(usize, u64)>,
    panels: [Shown; 3],
}

#[derive(Debug, Clone, Copy, Default)]
struct Shown {
    page: usize,
    /// Captions from here on wait for the panel to clear.
    until: Option<usize>,
}

impl Pages {
    /// Sets how long a page is. Another length divides the whole session again.
    pub fn set_every(&mut self, every: Option<u32>) {
        if self.every != every {
            *self = Self {
                every,
                ..Self::default()
            };
        }
    }

    /// Begins a page at each caption that starts long enough after the page before it. `starts`
    /// holds the sample position of every caption on screen, with the one still being spoken.
    pub fn note(&mut self, starts: impl Iterator<Item = u64>) {
        let Some(every) = self.every else {
            return;
        };
        let length = u64::from(every) * SAMPLE_RATE;
        let (last, mut began) = self.begun.last().copied().unwrap_or_default();
        for (index, start) in starts.enumerate().skip(last) {
            if index == 0 {
                // The session can begin with silence.
                began = start;
            } else if index > last && start.saturating_sub(began) >= length {
                self.begun.push((index, start));
                began = start;
            }
        }
    }

    /// Moves a panel to the newest page that it can begin, which clears it.
    /// Every caption before `finished` is ready to be shown in it.
    pub fn turn(&mut self, panel: usize, finished: usize, may_clear: bool) {
        let ready = self.begun.partition_point(|(first, _)| *first < finished);
        let shown = &mut self.panels[panel];
        if may_clear {
            shown.page = shown.page.max(ready);
        }
        shown.until = self
            .begun
            .get(ready.max(shown.page))
            .map(|(first, _)| *first);
    }

    /// The captions a panel shows. The last one of the page before is carried over.
    pub fn visible(&self, panel: usize) -> Range<usize> {
        let Shown { page, until } = self.panels[panel];
        let first = page.checked_sub(1).map_or(0, |page| self.begun[page].0 - 1);
        first..until.unwrap_or(usize::MAX)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(seconds: &[u64]) -> impl Iterator<Item = u64> {
        seconds.iter().map(|second| second * SAMPLE_RATE)
    }

    /// Whether the panel cleared.
    fn turn(pages: &mut Pages, panel: usize, finished: usize, may_clear: bool) -> bool {
        let before = pages.visible(panel).start;
        pages.turn(panel, finished, may_clear);
        pages.visible(panel).start != before
    }

    fn pages(every: u32, seconds: &[u64]) -> Pages {
        let mut pages = Pages::default();
        pages.set_every(Some(every));
        pages.note(at(seconds));
        pages
    }

    #[test]
    fn a_page_begins_with_the_first_caption_after_its_length() {
        // The time counts from the first caption of a page, so silence does not count.
        let mut pages = pages(30, &[10, 20, 39, 41, 60, 300, 310, 331]);
        assert!(turn(&mut pages, 0, usize::MAX, true));
        assert_eq!(
            pages.begun.iter().map(|b| b.0).collect::<Vec<_>>(),
            [3, 5, 7]
        );
        // The last old caption comes along.
        assert_eq!(pages.visible(0), 6..usize::MAX);
        assert!(!turn(&mut pages, 0, usize::MAX, true));
    }

    #[test]
    fn a_page_that_has_begun_stays() {
        let mut pages = pages(30, &[0, 30]);
        pages.turn(0, usize::MAX, true);
        // The live caption goes away, and comes back with another time.
        pages.note(at(&[0]));
        pages.note(at(&[0, 29, 31]));
        assert!(!turn(&mut pages, 0, usize::MAX, true));
        assert_eq!(pages.visible(0), 0..usize::MAX);
        pages.note(at(&[0, 29, 31, 60]));
        assert!(turn(&mut pages, 0, usize::MAX, true));
        assert_eq!(pages.visible(0), 2..usize::MAX);
    }

    #[test]
    fn a_slow_panel_keeps_its_page_until_it_is_finished() {
        let mut pages = pages(30, &[0, 10, 30, 40, 60]);
        for finished in [0, 1, 2] {
            assert!(!turn(&mut pages, 2, finished, true));
            assert_eq!(pages.visible(2), 0..2);
        }
        assert!(turn(&mut pages, 2, 3, true));
        assert_eq!(pages.visible(2), 1..4);
        assert!(turn(&mut pages, 2, 5, true));
        assert_eq!(pages.visible(2), 3..usize::MAX);
    }

    #[test]
    fn a_panel_being_read_does_not_clear() {
        let mut pages = pages(30, &[0, 30, 60]);
        assert!(!turn(&mut pages, 1, 2, false));
        assert_eq!(pages.visible(1), 0..2);
        pages.turn(1, 3, false);
        assert_eq!(pages.visible(1), 0..usize::MAX);
        assert!(turn(&mut pages, 1, 3, true));
        assert_eq!(pages.visible(1), 1..usize::MAX);
    }

    #[test]
    fn another_length_starts_over_and_none_shows_everything() {
        let mut pages = pages(30, &[0, 30, 60]);
        pages.turn(0, usize::MAX, true);
        pages.set_every(Some(30));
        assert_eq!(pages.visible(0), 1..usize::MAX);
        pages.set_every(Some(60));
        pages.note(at(&[0, 30, 60]));
        pages.turn(0, usize::MAX, true);
        assert_eq!(pages.visible(0), 1..usize::MAX);
        pages.set_every(None);
        pages.note(at(&[0, 30, 60]));
        assert!(!turn(&mut pages, 0, usize::MAX, true));
        assert_eq!(pages.visible(0), 0..usize::MAX);
    }
}
