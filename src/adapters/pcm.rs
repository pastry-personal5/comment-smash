//! Converts any mono input to 16 kHz PCM16, and wraps PCM16 as a WAV file.

use crate::domain::audio::SAMPLE_RATE;

const RATE: u32 = SAMPLE_RATE as u32;

/// Averages each output interval, carrying its fractional overlap to the next one.
pub struct Converter {
    input_rate: u32,
    filled: u32,
    weighted_sum: f32,
}

impl Converter {
    /// The input rate must be at least 16 kHz.
    pub fn new(input_rate: u32) -> Self {
        debug_assert!(input_rate >= RATE);
        Self {
            input_rate,
            filled: 0,
            weighted_sum: 0.0,
        }
    }

    pub fn push(&mut self, sample: f32) -> Option<i16> {
        let weight = RATE.min(self.input_rate - self.filled);
        self.filled += weight;
        self.weighted_sum += sample * weight as f32;
        if self.filled < self.input_rate {
            return None;
        }
        let average = self.weighted_sum / self.input_rate as f32;
        self.filled = RATE - weight;
        self.weighted_sum = sample * self.filled as f32;
        Some((average * 32768.0).round() as i16)
    }

    /// Mixes the channels of each frame into one.
    pub fn convert(&mut self, samples: &[f32], channels: usize) -> Vec<i16> {
        samples
            .chunks_exact(channels)
            .filter_map(|frame| self.push(frame.iter().sum::<f32>() / channels as f32))
            .collect()
    }
}

/// Bytes before the samples of a WAV file.
pub const HEADER: usize = 44;

pub fn wav(samples: &[i16]) -> Vec<u8> {
    let mut wav = header((samples.len() * 2) as u32);
    wav.reserve(samples.len() * 2);
    wav.extend(samples.iter().flat_map(|sample| sample.to_le_bytes()));
    wav
}

/// What comes before `bytes` of samples.
pub fn header(bytes: u32) -> Vec<u8> {
    let mut wav = Vec::with_capacity(HEADER);
    wav.extend_from_slice(b"RIFF");
    wav.extend_from_slice(&(36 + bytes).to_le_bytes());
    wav.extend_from_slice(b"WAVEfmt ");
    wav.extend_from_slice(&16_u32.to_le_bytes());
    wav.extend_from_slice(&1_u16.to_le_bytes()); // PCM
    wav.extend_from_slice(&1_u16.to_le_bytes()); // mono
    wav.extend_from_slice(&RATE.to_le_bytes());
    wav.extend_from_slice(&(RATE * 2).to_le_bytes());
    wav.extend_from_slice(&2_u16.to_le_bytes());
    wav.extend_from_slice(&16_u16.to_le_bytes());
    wav.extend_from_slice(b"data");
    wav.extend_from_slice(&bytes.to_le_bytes());
    wav
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_fractional_rate_keeps_duration_and_level() {
        let mut converter = Converter::new(44_100);
        let output = converter.convert(&[0.25; 88_200], 2);
        assert_eq!(output.len(), 16_000);
        assert!(output.iter().all(|&sample| sample == 8192));
    }
}
