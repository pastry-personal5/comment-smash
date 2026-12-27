//! Splits microphone audio into phrases at pauses.

use std::collections::VecDeque;

pub const SAMPLE_RATE: usize = 16_000;
const FRAME: usize = SAMPLE_RATE / 10;
/// Higher settings hear fainter speech and more crowd noise.
pub const SENSITIVITY: std::ops::RangeInclusive<u8> = 1..=10;
pub const DEFAULT_SENSITIVITY: u8 = 8;
/// Below this level even a silent input's own noise would count as speech.
const MIN_LEVEL: f64 = 0.0002;
/// The background is the quietest tenth of the last half minute.
const BACKGROUND_FRAMES: usize = 300;
const PAUSE_FRAMES: usize = 7;
const MIN_VOICED_FRAMES: usize = 3;
const LEAD_IN_FRAMES: usize = 3;
/// Speech without a pause is cut at the quietest frame near this length.
const MAX_FRAMES: usize = 150;
const CUT_SEARCH_FRAMES: usize = 50;

pub struct Phrase {
    pub audio: Vec<i16>,
    /// The previous phrase was cut without a pause, so this one may continue its sentence.
    pub after_cut: bool,
}

#[derive(Default)]
pub struct Phrases {
    audio: Vec<i16>,
    /// Loudness of each complete frame in `audio`.
    levels: Vec<f64>,
    /// Whether each of those frames holds speech.
    voiced: Vec<bool>,
    /// Loudness of recent frames, including those already taken.
    recent: VecDeque<f64>,
    after_cut: bool,
}

impl Phrases {
    /// Adds audio and returns the phrases it completes.
    pub fn push(&mut self, samples: &[i16], sensitivity: u8) -> Vec<Phrase> {
        self.audio.extend_from_slice(samples);
        let mut phrases = Vec::new();
        while let Some(frame) = self.audio.get(self.levels.len() * FRAME..)
            && frame.len() >= FRAME
        {
            let level = level(&frame[..FRAME]);
            self.levels.push(level);
            self.recent.push_back(level);
            if self.recent.len() > BACKGROUND_FRAMES {
                self.recent.pop_front();
            }
            let threshold = (self.background() * speech_ratio(sensitivity)).max(MIN_LEVEL);
            self.voiced.push(level >= threshold);
            let frames = self.levels.len();
            let quiet = self.voiced.iter().rev().take_while(|voiced| !**voiced);
            if quiet.count() >= PAUSE_FRAMES.min(frames) {
                if self.has_speech() {
                    phrases.push(self.phrase(frames, false));
                } else {
                    // Silence or a click: keep a lead-in for the next word.
                    self.after_cut = false;
                    self.take(frames.saturating_sub(LEAD_IN_FRAMES));
                }
            } else if frames >= MAX_FRAMES {
                let search = frames - CUT_SEARCH_FRAMES;
                let quietest = (search..frames)
                    .min_by(|a, b| self.levels[*a].total_cmp(&self.levels[*b]))
                    .unwrap_or(frames - 1);
                phrases.push(self.phrase(quietest + 1, true));
            }
        }
        phrases
    }

    /// Returns the unfinished phrase when recording stops.
    pub fn finish(self) -> Option<Phrase> {
        self.has_speech().then_some(Phrase {
            audio: self.audio,
            after_cut: self.after_cut,
        })
    }

    fn background(&self) -> f64 {
        let mut levels: Vec<_> = self.recent.iter().copied().collect();
        levels.sort_by(f64::total_cmp);
        levels[(levels.len() - 1) / 10]
    }

    fn has_speech(&self) -> bool {
        self.voiced.iter().filter(|voiced| **voiced).count() >= MIN_VOICED_FRAMES
    }

    fn phrase(&mut self, frames: usize, cut: bool) -> Phrase {
        Phrase {
            audio: self.take(frames),
            after_cut: std::mem::replace(&mut self.after_cut, cut),
        }
    }

    fn take(&mut self, frames: usize) -> Vec<i16> {
        self.levels.drain(..frames);
        self.voiced.drain(..frames);
        self.audio.drain(..frames * FRAME).collect()
    }
}

/// How much louder than the background speech must be: 1.1 at the highest setting, 2.0 at the
/// lowest. Input volume varies too much for a fixed level.
fn speech_ratio(sensitivity: u8) -> f64 {
    1.1 + 0.1 * f64::from(SENSITIVITY.end().saturating_sub(sensitivity))
}

fn level(frame: &[i16]) -> f64 {
    let sum: f64 = frame
        .iter()
        .map(|s| (f64::from(*s) / 32768.0).powi(2))
        .sum();
    (sum / frame.len() as f64).sqrt()
}

pub fn wav(samples: &[i16]) -> Vec<u8> {
    let bytes = (samples.len() * 2) as u32;
    let rate = SAMPLE_RATE as u32;
    let mut wav = Vec::with_capacity(44 + samples.len() * 2);
    wav.extend_from_slice(b"RIFF");
    wav.extend_from_slice(&(36 + bytes).to_le_bytes());
    wav.extend_from_slice(b"WAVEfmt ");
    wav.extend_from_slice(&16_u32.to_le_bytes());
    wav.extend_from_slice(&1_u16.to_le_bytes()); // PCM
    wav.extend_from_slice(&1_u16.to_le_bytes()); // mono
    wav.extend_from_slice(&rate.to_le_bytes());
    wav.extend_from_slice(&(rate * 2).to_le_bytes());
    wav.extend_from_slice(&2_u16.to_le_bytes());
    wav.extend_from_slice(&16_u16.to_le_bytes());
    wav.extend_from_slice(b"data");
    wav.extend_from_slice(&bytes.to_le_bytes());
    wav.extend(samples.iter().flat_map(|sample| sample.to_le_bytes()));
    wav
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Speech-like audio: loudness changes from one tenth of a second to the next.
    fn speech(seconds: f64, loudness: i16) -> Vec<i16> {
        (0..(seconds * SAMPLE_RATE as f64) as usize)
            .map(|i| loudness + loudness * (i / FRAME % 4) as i16 / 2)
            .collect()
    }

    fn tone(seconds: f64) -> Vec<i16> {
        speech(seconds, 3_000)
    }

    fn noise(seconds: f64, loudness: i16) -> Vec<i16> {
        vec![loudness; (seconds * SAMPLE_RATE as f64) as usize]
    }

    fn silence(seconds: f64) -> Vec<i16> {
        vec![0; (seconds * SAMPLE_RATE as f64) as usize]
    }

    #[test]
    fn splits_at_pauses_and_ignores_silence_and_clicks() {
        let mut phrases = Phrases::default();
        assert!(phrases.push(&silence(5.0), DEFAULT_SENSITIVITY).is_empty());
        assert!(phrases.push(&tone(0.1), DEFAULT_SENSITIVITY).is_empty());
        assert!(phrases.push(&silence(1.0), DEFAULT_SENSITIVITY).is_empty());
        assert!(phrases.push(&tone(2.0), DEFAULT_SENSITIVITY).is_empty());
        let done = phrases.push(&silence(1.0), DEFAULT_SENSITIVITY);
        assert_eq!(done.len(), 1);
        // The phrase keeps its lead-in and the pause that ended it.
        assert_eq!(done[0].audio.len(), 30 * FRAME);
        assert!(phrases.push(&tone(1.0), DEFAULT_SENSITIVITY).is_empty());
        assert!(phrases.finish().is_some());
        assert!(Phrases::default().finish().is_none());
    }

    #[test]
    fn cuts_nonstop_speech_without_losing_audio() {
        let mut phrases = Phrases::default();
        let speech = tone(40.0);
        let mut done: Vec<_> = speech
            .chunks(170)
            .flat_map(|chunk| phrases.push(chunk, DEFAULT_SENSITIVITY))
            .collect();
        assert!(done.len() >= 2);
        assert!(
            done.iter()
                .all(|phrase| phrase.audio.len() <= MAX_FRAMES * FRAME)
        );
        done.extend(phrases.finish());
        assert!(!done[0].after_cut);
        assert!(done[1..].iter().all(|phrase| phrase.after_cut));
        let audio: Vec<_> = done.into_iter().flat_map(|phrase| phrase.audio).collect();
        assert_eq!(audio, speech);
    }

    #[test]
    fn a_pause_after_a_cut_starts_a_new_sentence() {
        let mut phrases = Phrases::default();
        assert_eq!(phrases.push(&tone(15.0), DEFAULT_SENSITIVITY).len(), 1);
        // Finish the rest of the cut speech, then pause.
        let rest = phrases.push(&silence(2.0), DEFAULT_SENSITIVITY);
        assert!(rest.iter().all(|phrase| phrase.after_cut));
        phrases.push(&tone(1.0), DEFAULT_SENSITIVITY);
        assert!(!phrases.finish().unwrap().after_cut);
    }

    #[test]
    fn hears_faint_speech_over_a_crowd_at_any_volume() {
        for volume in [1, 100] {
            let mut phrases = Phrases::default();
            assert!(
                phrases
                    .push(&noise(5.0, 20 * volume), DEFAULT_SENSITIVITY)
                    .is_empty()
            );
            assert!(
                phrases
                    .push(&speech(3.0, 40 * volume), DEFAULT_SENSITIVITY)
                    .is_empty()
            );
            let done = phrases.push(&noise(2.0, 20 * volume), DEFAULT_SENSITIVITY);
            assert_eq!(done.len(), 1, "volume {volume}");
            assert!(done[0].audio.len() >= 30 * FRAME);
            assert!(
                phrases
                    .push(&noise(40.0, 20 * volume), DEFAULT_SENSITIVITY)
                    .is_empty()
            );
            assert!(phrases.finish().is_none());
        }
    }

    #[test]
    fn sensitivity_decides_whether_faint_speech_counts() {
        // Peaks 1.5 times as loud as the background.
        let audio = [noise(5.0, 200), noise(1.0, 300), noise(2.0, 200)].concat();
        let heard = |sensitivity| Phrases::default().push(&audio, sensitivity).len();
        assert_eq!(heard(*SENSITIVITY.start()), 0);
        assert_eq!(heard(DEFAULT_SENSITIVITY), 1);
        assert_eq!(heard(*SENSITIVITY.end()), 1);
    }
}
