//! Splits microphone audio into phrases at pauses, following oMLX's own live segmenter.

pub const SAMPLE_RATE: usize = 16_000;
const FRAME: usize = SAMPLE_RATE / 10;
const QUIET_LEVEL: f64 = 0.01;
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
    after_cut: bool,
}

impl Phrases {
    /// Adds audio and returns the phrases it completes.
    pub fn push(&mut self, samples: &[i16]) -> Vec<Phrase> {
        self.audio.extend_from_slice(samples);
        let mut phrases = Vec::new();
        while let Some(frame) = self.audio.get(self.levels.len() * FRAME..)
            && frame.len() >= FRAME
        {
            self.levels.push(level(&frame[..FRAME]));
            let frames = self.levels.len();
            let quiet = self.levels.iter().rev().take_while(|l| **l < QUIET_LEVEL);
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

    fn has_speech(&self) -> bool {
        self.levels.iter().filter(|l| **l >= QUIET_LEVEL).count() >= MIN_VOICED_FRAMES
    }

    fn phrase(&mut self, frames: usize, cut: bool) -> Phrase {
        Phrase {
            audio: self.take(frames),
            after_cut: std::mem::replace(&mut self.after_cut, cut),
        }
    }

    fn take(&mut self, frames: usize) -> Vec<i16> {
        self.levels.drain(..frames);
        self.audio.drain(..frames * FRAME).collect()
    }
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

    fn tone(seconds: f64) -> Vec<i16> {
        vec![3_000; (seconds * SAMPLE_RATE as f64) as usize]
    }

    fn silence(seconds: f64) -> Vec<i16> {
        vec![0; (seconds * SAMPLE_RATE as f64) as usize]
    }

    #[test]
    fn splits_at_pauses_and_ignores_silence_and_clicks() {
        let mut phrases = Phrases::default();
        assert!(phrases.push(&silence(5.0)).is_empty());
        assert!(phrases.push(&tone(0.1)).is_empty());
        assert!(phrases.push(&silence(1.0)).is_empty());
        assert!(phrases.push(&tone(2.0)).is_empty());
        let done = phrases.push(&silence(1.0));
        assert_eq!(done.len(), 1);
        // The phrase keeps its lead-in and the pause that ended it.
        assert_eq!(done[0].audio.len(), 30 * FRAME);
        assert!(phrases.push(&tone(1.0)).is_empty());
        assert!(phrases.finish().is_some());
        assert!(Phrases::default().finish().is_none());
    }

    #[test]
    fn cuts_nonstop_speech_without_losing_audio() {
        let mut phrases = Phrases::default();
        let speech = tone(40.0);
        let mut done: Vec<_> = speech
            .chunks(170)
            .flat_map(|chunk| phrases.push(chunk))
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
        assert_eq!(phrases.push(&tone(15.0)).len(), 1);
        // Finish the rest of the cut speech, then pause.
        let rest = phrases.push(&silence(2.0));
        assert!(rest.iter().all(|phrase| phrase.after_cut));
        phrases.push(&tone(1.0));
        assert!(!phrases.finish().unwrap().after_cut);
    }
}
