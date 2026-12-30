use cpal::{
    Device, FromSample, Sample, SampleFormat, SizedSample, Stream, StreamConfig,
    traits::{DeviceTrait, HostTrait, StreamTrait},
};
use std::fmt;
use tokio::sync::mpsc;

const SAMPLE_RATE: u32 = 16_000;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Source {
    #[default]
    Microphone,
    SystemAudio,
}

impl fmt::Display for Source {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Microphone => "Microphone",
            Self::SystemAudio => "System audio",
        })
    }
}

pub fn start(
    source: Source,
    samples: mpsc::Sender<Vec<i16>>,
    errors: mpsc::Sender<String>,
) -> Result<Stream, String> {
    let host = cpal::default_host();
    let (device, supported, permission) = match source {
        Source::Microphone => {
            let device = host
                .default_input_device()
                .ok_or("No default audio input. Choose an input in macOS Sound settings.")?;
            let supported = device.default_input_config();
            (device, supported, "Microphone")
        }
        Source::SystemAudio => {
            let device = host
                .default_output_device()
                .ok_or("No default audio output. Choose an output in macOS Sound settings.")?;
            // CPAL uses Core Audio loopback only for output-only devices.
            if device.supports_input() {
                return Err("System audio needs an output-only device. Choose Mac speakers or another output-only device in macOS Sound settings.".into());
            }
            let supported = device.default_output_config();
            (device, supported, "Screen & System Audio Recording")
        }
    };
    let supported = supported.map_err(|e| format!("Cannot read the {source} format: {e}"))?;
    let config = supported.config();
    if config.channels == 0 || config.sample_rate < SAMPLE_RATE {
        return Err(format!(
            "{source} must have at least one channel and sample at 16 kHz or higher."
        ));
    }
    let stream = match supported.sample_format() {
        SampleFormat::F32 => build::<f32>(&device, &config, samples, errors),
        SampleFormat::F64 => build::<f64>(&device, &config, samples, errors),
        SampleFormat::I16 => build::<i16>(&device, &config, samples, errors),
        SampleFormat::I32 => build::<i32>(&device, &config, samples, errors),
        SampleFormat::U16 => build::<u16>(&device, &config, samples, errors),
        format => {
            return Err(format!("Unsupported {source} format ({format:?})."));
        }
    }
    .map_err(|e| format!("Cannot open {source}: {e}. Check macOS {permission} access."))?;
    stream
        .play()
        .map_err(|e| format!("Cannot start {source}: {e}. Check macOS {permission} access."))?;
    Ok(stream)
}

fn build<T>(
    device: &Device,
    config: &StreamConfig,
    samples: mpsc::Sender<Vec<i16>>,
    errors: mpsc::Sender<String>,
) -> Result<Stream, cpal::BuildStreamError>
where
    T: SizedSample,
    f32: FromSample<T>,
{
    let channels = usize::from(config.channels);
    let mut converter = MonoPcm::new(config.sample_rate);
    let backlog = errors.clone();
    device.build_input_stream(
        config,
        move |input: &[T], _| {
            // Limit each message to at most one second of output, including on large callbacks.
            let frame_batch = SAMPLE_RATE as usize * channels;
            for batch in input.chunks(frame_batch) {
                let mut pcm = Vec::with_capacity(batch.len() / channels);
                for frame in batch.chunks_exact(channels) {
                    let mono =
                        frame.iter().copied().map(f32::from_sample).sum::<f32>() / channels as f32;
                    if let Some(sample) = converter.push(mono) {
                        pcm.push(sample);
                    }
                }
                if !pcm.is_empty()
                    && let Err(error) = samples.try_send(pcm)
                {
                    if matches!(error, mpsc::error::TrySendError::Full(_)) {
                        let _ = backlog.try_send(
                            "Audio delivery fell behind the input. Start a new session.".into(),
                        );
                    }
                    break;
                }
            }
        },
        move |error| {
            let _ = errors.try_send(format!("Audio input failed: {error}"));
        },
        None,
    )
}

struct MonoPcm {
    input_rate: u32,
    filled: u32,
    weighted_sum: f32,
}

impl MonoPcm {
    fn new(input_rate: u32) -> Self {
        Self {
            input_rate,
            filled: 0,
            weighted_sum: 0.0,
        }
    }

    fn push(&mut self, sample: f32) -> Option<i16> {
        // Average each output interval, carrying its fractional overlap across callbacks.
        let weight = SAMPLE_RATE.min(self.input_rate - self.filled);
        self.filled += weight;
        self.weighted_sum += sample * weight as f32;
        if self.filled < self.input_rate {
            return None;
        }
        let average = self.weighted_sum / self.input_rate as f32;
        self.filled = SAMPLE_RATE - weight;
        self.weighted_sum = sample * self.filled as f32;
        Some((average * 32768.0).round() as i16)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fractional_input_rate_preserves_duration_and_signal() {
        let mut converter = MonoPcm::new(44_100);
        let output: Vec<_> = (0..44_100).filter_map(|_| converter.push(0.25)).collect();
        assert_eq!(output.len(), 16_000);
        assert!(output.iter().all(|&sample| sample == 8192));
    }
}
