//! Captures the microphone, or the sound the Mac plays, without changing what is heard.

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, mpsc as sync};
use std::thread;
use std::time::{Duration, Instant};

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{Device, ErrorKind, FromSample, SampleFormat, SizedSample, Stream, StreamConfig};
use tokio::sync::oneshot::error::TryRecvError;
use tokio::sync::{mpsc, oneshot};

use super::pcm::Converter;
use crate::app::session::{AudioEvent, AudioInput, AudioInputs, Pending};
use crate::domain::audio::{Audio, Interval, SAMPLE_RATE};
use crate::domain::session::{AudioSource, Failure};

/// Callbacks that can wait for conversion. This is most of a second at usual sizes.
const WAITING: usize = 64;
const CHECK_STOP: Duration = Duration::from_millis(50);
const CHECK_OUTPUT: Duration = Duration::from_secs(1);

pub struct Capture;

impl AudioInputs for Capture {
    fn open(&self, source: AudioSource) -> Pending<Result<AudioInput, Failure>> {
        Box::pin(async move {
            let (sender, events) = mpsc::channel(64);
            let (stop, stopped) = oneshot::channel();
            let (ready, opened) = oneshot::channel();
            // The device stays on one thread, because opening it can block.
            thread::Builder::new()
                .name("audio capture".into())
                .spawn(move || run(source, ready, &sender, stopped))
                .map_err(|_| Failure::AudioLost)?;
            opened.await.unwrap_or(Err(Failure::AudioLost))?;
            Ok(AudioInput { events, stop })
        })
    }
}

/// Samples from one callback, after `lost` frames that found the queue full.
struct Chunk {
    lost: u64,
    samples: Vec<f32>,
}

struct Open {
    stream: Stream,
    /// The device whose sound is captured, for System audio.
    output: Option<Device>,
    chunks: sync::Receiver<Chunk>,
    errors: sync::Receiver<ErrorKind>,
    /// Frames lost since the last chunk that arrived.
    lost: Arc<AtomicU64>,
    rate: u32,
    channels: usize,
}

fn run(
    source: AudioSource,
    ready: oneshot::Sender<Result<(), Failure>>,
    events: &mpsc::Sender<AudioEvent>,
    mut stopped: oneshot::Receiver<()>,
) {
    let open = match open(source) {
        Ok(open) => open,
        Err(failure) => {
            let _ = ready.send(Err(failure));
            return;
        }
    };
    tracing::info!(
        ?source,
        rate = open.rate,
        channels = open.channels,
        "capture started"
    );
    if ready.send(Ok(())).is_err() {
        return;
    }
    let mut timeline = Timeline::new(open.rate, open.channels);
    let mut stream = Some(open.stream);
    let began = Instant::now();
    let mut heard = false;
    let mut output_checked = Instant::now();
    loop {
        // Anything but "not yet" means Stop, or that the session is gone.
        if stream.is_some() && stopped.try_recv() != Err(TryRecvError::Empty) {
            // This ends the callbacks. What they queued is still read below.
            stream = None;
        }
        if let Some(kind) = open.errors.try_iter().find(|kind| is_fatal(*kind)) {
            tracing::warn!(?kind, "capture failed");
            let _ = events.blocking_send(AudioEvent::Failed(failure(kind)));
            return;
        }
        // The audio library does not report this. The old device would just stay silent.
        if stream.is_some() && open.output.is_some() && output_checked.elapsed() >= CHECK_OUTPUT {
            output_checked = Instant::now();
            if cpal::default_host().default_output_device() != open.output {
                tracing::warn!("output device changed");
                let _ = events.blocking_send(AudioEvent::Failed(Failure::AudioLost));
                return;
            }
        }
        let audio = match open.chunks.recv_timeout(CHECK_STOP) {
            Ok(chunk) => {
                if !heard {
                    heard = true;
                    timeline.wait(began.elapsed());
                }
                timeline.add(&chunk)
            }
            Err(sync::RecvTimeoutError::Timeout) => continue,
            Err(sync::RecvTimeoutError::Disconnected) => break,
        };
        for audio in audio {
            if events.blocking_send(AudioEvent::Audio(audio)).is_err() {
                return;
            }
        }
    }
    let lost = open.lost.load(Ordering::Relaxed);
    if let Some(gap) = timeline.lose(lost) {
        let _ = events.blocking_send(AudioEvent::Audio(gap));
    }
}

fn open(source: AudioSource) -> Result<Open, Failure> {
    let host = cpal::default_host();
    let (device, supported) = match source {
        AudioSource::Microphone => {
            let device = host.default_input_device().ok_or(Failure::NoAudioDevice)?;
            let supported = device.default_input_config();
            (device, supported)
        }
        AudioSource::SystemAudio => {
            let device = host.default_output_device().ok_or(Failure::NoAudioDevice)?;
            // For a device with an input, the audio library would record that input instead.
            if device.supports_input() {
                return Err(Failure::DeviceNotOutputOnly);
            }
            let supported = device.default_output_config();
            (device, supported)
        }
    };
    let supported = supported.map_err(|error| failure(error.kind()))?;
    let config = supported.config();
    if config.channels == 0 || u64::from(config.sample_rate) < SAMPLE_RATE {
        return Err(Failure::AudioFormat);
    }
    let (sender, chunks) = sync::sync_channel(WAITING);
    let (error_sender, errors) = sync::channel();
    let lost = Arc::new(AtomicU64::new(0));
    let build = match supported.sample_format() {
        SampleFormat::F32 => build::<f32>,
        SampleFormat::I16 => build::<i16>,
        SampleFormat::I32 => build::<i32>,
        _ => return Err(Failure::AudioFormat),
    };
    let stream = build(&device, config, sender, error_sender, lost.clone())
        .and_then(|stream| stream.play().map(|()| stream))
        .map_err(|error| failure(error.kind()))?;
    Ok(Open {
        stream,
        output: (source == AudioSource::SystemAudio).then_some(device),
        chunks,
        errors,
        lost,
        rate: config.sample_rate,
        channels: usize::from(config.channels),
    })
}

fn build<T: SizedSample>(
    device: &Device,
    config: StreamConfig,
    chunks: sync::SyncSender<Chunk>,
    errors: sync::Sender<ErrorKind>,
    lost: Arc<AtomicU64>,
) -> Result<Stream, cpal::Error>
where
    f32: FromSample<T>,
{
    let channels = u64::from(config.channels);
    device.build_input_stream(
        config,
        move |input: &[T], _: &_| {
            let chunk = Chunk {
                lost: lost.swap(0, Ordering::Relaxed),
                samples: input
                    .iter()
                    .map(|sample| f32::from_sample_(*sample))
                    .collect(),
            };
            // Never waits here, because that would disturb the audio device.
            if let Err(sync::TrySendError::Full(chunk)) = chunks.try_send(chunk) {
                let frames = chunk.samples.len() as u64 / channels;
                lost.fetch_add(chunk.lost + frames, Ordering::Relaxed);
            }
        },
        move |error| {
            let _ = errors.send(error.kind());
        },
        None,
    )
}

/// Places converted audio by sample position, leaving room for what was lost.
struct Timeline {
    rate: u32,
    channels: usize,
    converter: Converter,
    position: u64,
}

impl Timeline {
    fn new(rate: u32, channels: usize) -> Self {
        Self {
            rate,
            channels,
            converter: Converter::new(rate),
            position: 0,
        }
    }

    /// Counts the time before the first samples. System audio sends none until something plays.
    fn wait(&mut self, waited: Duration) {
        self.position = waited.as_millis() as u64 * SAMPLE_RATE / 1000;
    }

    fn add(&mut self, chunk: &Chunk) -> Vec<Audio> {
        let gap = self.lose(chunk.lost);
        let samples = self.converter.convert(&chunk.samples, self.channels);
        let start = self.position;
        self.position += samples.len() as u64;
        let frame = (!samples.is_empty()).then_some(Audio::Frame { start, samples });
        gap.into_iter().chain(frame).collect()
    }

    fn lose(&mut self, frames: u64) -> Option<Audio> {
        let samples = frames * SAMPLE_RATE / u64::from(self.rate);
        if samples == 0 {
            return None;
        }
        self.converter = Converter::new(self.rate);
        let start = self.position;
        self.position += samples;
        Some(Audio::Gap(Interval::new(start, self.position)))
    }
}

/// Some reports are only warnings, and the audio goes on.
fn is_fatal(kind: ErrorKind) -> bool {
    !matches!(
        kind,
        ErrorKind::Xrun | ErrorKind::RealtimeDenied | ErrorKind::DeviceChanged
    )
}

fn failure(kind: ErrorKind) -> Failure {
    match kind {
        ErrorKind::PermissionDenied => Failure::AudioPermission,
        ErrorKind::UnsupportedConfig => Failure::AudioFormat,
        _ => Failure::AudioLost,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lost_audio_moves_later_audio_and_is_reported() {
        let mut timeline = Timeline::new(48_000, 2);
        let second = |lost| Chunk {
            lost,
            samples: vec![0.5; 96_000],
        };
        assert_eq!(
            timeline.add(&second(0))[0].interval(),
            Interval::new(0, 16_000)
        );
        let audio = timeline.add(&second(24_000));
        assert_eq!(audio[0], Audio::Gap(Interval::new(16_000, 24_000)));
        assert_eq!(audio[1].interval(), Interval::new(24_000, 40_000));
        assert_eq!(
            timeline.lose(48_000),
            Some(Audio::Gap(Interval::new(40_000, 56_000)))
        );
        assert_eq!(timeline.lose(0), None);
    }

    #[test]
    fn audio_after_a_quiet_start_keeps_its_time() {
        let mut timeline = Timeline::new(48_000, 1);
        timeline.wait(Duration::from_secs(40));
        let audio = timeline.add(&Chunk {
            lost: 0,
            samples: vec![0.5; 48_000],
        });
        assert_eq!(audio.len(), 1);
        assert_eq!(audio[0].interval(), Interval::new(640_000, 656_000));
    }
}
