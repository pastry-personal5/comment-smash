use clap::ValueEnum;
use serde::Serialize;

#[derive(Clone, Copy, Serialize, ValueEnum)]
#[serde(rename_all = "kebab-case")]
pub enum Mode {
    Gain,
    HighPass,
    Both,
}

impl Mode {
    // Each upload is decoded independently. Reset filter state at its boundary.
    pub fn apply(self, pcm: &mut [u8], rate: u32) {
        if !matches!(self, Self::Gain) {
            let alpha = (-std::f64::consts::TAU * 100.0 / rate as f64).exp();
            let mut low = 0.0;
            for bytes in pcm.as_chunks_mut::<2>().0 {
                let sample = read(bytes);
                low += (1.0 - alpha) * (sample - low);
                write(bytes, sample - low);
            }
        }
        if !matches!(self, Self::HighPass) {
            let peak = pcm
                .as_chunks::<2>()
                .0
                .iter()
                .map(|b| read(b).abs())
                .fold(0.0, f64::max);
            let gain = (32000.0 / peak).clamp(1.0, 8.0);
            for bytes in pcm.as_chunks_mut::<2>().0 {
                let scaled = read(bytes) * gain;
                write(bytes, scaled);
            }
        }
    }
}

fn read(bytes: &[u8]) -> f64 {
    i16::from_le_bytes([bytes[0], bytes[1]]) as f64
}

fn write(bytes: &mut [u8], value: f64) {
    bytes.copy_from_slice(&(value.round() as i16).to_le_bytes());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gain_respects_headroom_and_silence() {
        for (sample, expected) in [(0i16, 0), (-100, -800), (16000, 32000), (i16::MIN, -32768)] {
            let mut bytes = sample.to_le_bytes();
            Mode::Gain.apply(&mut bytes, 48000);
            assert_eq!(i16::from_le_bytes(bytes), expected);
        }
    }

    #[test]
    fn filter_removes_dc_before_gain() {
        let mut bytes = 100i16.to_le_bytes().repeat(1000);
        Mode::Both.apply(&mut bytes, 48000);
        assert!(read(&bytes) > 700.0);
        assert_eq!(read(&bytes[1998..]), 0.0);
    }
}
