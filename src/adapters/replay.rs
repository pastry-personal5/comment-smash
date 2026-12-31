//! Plays a WAV file into a session at normal speed, for development and qualification.

use std::fs::File;
use std::io::{self, BufReader, Read, Seek, SeekFrom};
use std::path::PathBuf;
use std::time::Duration;

use tokio::sync::{mpsc, oneshot};
use tokio::time::{Instant, sleep_until};

use super::pcm::Converter;
use crate::app::session::{AudioEvent, AudioInput, AudioInputs, Pending};
use crate::domain::audio::Audio;
use crate::domain::session::{AudioSource, Failure};

const FRAME: Duration = Duration::from_millis(100);

pub struct Replay {
    pub path: PathBuf,
}

impl AudioInputs for Replay {
    fn open(&self, _: AudioSource) -> Pending<Result<AudioInput, Failure>> {
        let opened = File::open(&self.path)
            .map_err(|_| Failure::NoAudioDevice)
            .and_then(|file| Wav::read(BufReader::new(file)).map_err(|_| Failure::AudioFormat));
        Box::pin(async move {
            let wav = opened?;
            let (sender, events) = mpsc::channel(64);
            let (stop, stopped) = oneshot::channel();
            tokio::spawn(play(wav, sender, stopped));
            Ok(AudioInput { events, stop })
        })
    }
}

async fn play(
    mut wav: Wav<impl Read>,
    events: mpsc::Sender<AudioEvent>,
    mut stopped: oneshot::Receiver<()>,
) {
    let mut converter = Converter::new(wav.rate);
    let mut start = 0;
    let mut due = Instant::now();
    loop {
        let event = match wav.next_samples() {
            Ok(samples) if samples.is_empty() => return,
            Ok(samples) => {
                let samples = converter.convert(&samples, wav.channels);
                let frame = Audio::Frame { start, samples };
                start = frame.interval().end;
                AudioEvent::Audio(frame)
            }
            Err(_) => AudioEvent::Failed(Failure::AudioLost),
        };
        // A frame arrives when its last sample was heard.
        due += FRAME;
        tokio::select! {
            _ = &mut stopped => return,
            () = sleep_until(due) => {}
        }
        let failed = matches!(event, AudioEvent::Failed(_));
        if events.send(event).await.is_err() || failed {
            return;
        }
    }
}

/// A 16-bit PCM WAV file, positioned at its samples.
struct Wav<R> {
    rate: u32,
    channels: usize,
    data: io::Take<R>,
}

impl<R: Read + Seek> Wav<R> {
    fn read(mut file: R) -> io::Result<Self> {
        let invalid = || io::Error::from(io::ErrorKind::InvalidData);
        let mut riff = [0; 12];
        file.read_exact(&mut riff)?;
        if &riff[..4] != b"RIFF" || &riff[8..] != b"WAVE" {
            return Err(invalid());
        }
        let mut format = None;
        loop {
            let mut header = [0; 8];
            file.read_exact(&mut header)?;
            let size = u32::from_le_bytes([header[4], header[5], header[6], header[7]]);
            match &header[..4] {
                b"fmt " if size >= 16 => {
                    let mut fields = [0; 16];
                    file.read_exact(&mut fields)?;
                    let short = |at: usize| u16::from_le_bytes([fields[at], fields[at + 1]]);
                    let rate = u32::from_le_bytes([fields[4], fields[5], fields[6], fields[7]]);
                    // 0xFFFE is the extended form that some editors write for plain PCM.
                    if !matches!(short(0), 1 | 0xFFFE)
                        || short(14) != 16
                        || short(2) == 0
                        || rate < 16_000
                    {
                        return Err(invalid());
                    }
                    format = Some((rate, usize::from(short(2))));
                    file.seek(SeekFrom::Current(i64::from(size - 16 + size % 2)))?;
                }
                b"data" => {
                    let (rate, channels) = format.ok_or_else(invalid)?;
                    return Ok(Self {
                        rate,
                        channels,
                        data: file.take(u64::from(size)),
                    });
                }
                _ => {
                    file.seek(SeekFrom::Current(i64::from(size) + i64::from(size % 2)))?;
                }
            }
        }
    }
}

impl<R: Read> Wav<R> {
    /// The next tenth of a second, or nothing at the end.
    fn next_samples(&mut self) -> io::Result<Vec<f32>> {
        let bytes = self.rate as u64 / 10 * self.channels as u64 * 2;
        let mut data = Vec::new();
        self.data.by_ref().take(bytes).read_to_end(&mut data)?;
        Ok(data
            .as_chunks()
            .0
            .iter()
            .map(|sample| f32::from(i16::from_le_bytes(*sample)) / 32768.0)
            .collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::adapters::pcm;
    use std::io::Cursor;

    #[test]
    fn reads_samples_past_other_chunks() {
        let plain = pcm::wav(&[1000, -1000, 500]);
        let mut file = plain[..36].to_vec();
        file.extend(b"LIST\x03\0\0\0abc\0");
        file.extend(&plain[36..]);
        let mut wav = Wav::read(Cursor::new(file)).unwrap();
        assert_eq!((wav.rate, wav.channels), (16_000, 1));
        let samples = wav.next_samples().unwrap();
        assert_eq!(samples[1] * 32768.0, -1000.0);
        assert_eq!(samples.len(), 3);
        assert!(wav.next_samples().unwrap().is_empty());
        assert!(Wav::read(Cursor::new(b"RIFF????WAVE")).is_err());
    }

    #[tokio::test(start_paused = true)]
    async fn plays_at_normal_speed_and_then_ends() {
        let wav = Wav::read(Cursor::new(pcm::wav(&[1; 16_000]))).unwrap();
        let (sender, mut events) = mpsc::channel(4);
        let (_stop, stopped) = oneshot::channel();
        let began = Instant::now();
        tokio::spawn(play(wav, sender, stopped));
        let mut end = 0;
        while let Some(AudioEvent::Audio(audio)) = events.recv().await {
            assert_eq!(audio.interval().start, end);
            end = audio.interval().end;
        }
        assert_eq!((end, began.elapsed().as_millis()), (16_000, 1000));
    }
}
