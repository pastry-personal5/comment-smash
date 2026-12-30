use std::fs::File;
use std::io::{self, Read, Seek, SeekFrom};
use std::path::Path;

pub const HEADER_BYTES: usize = 44;

pub struct Wav {
    file: File,
    pub file_bytes: u64,
    pub sample_rate: u32,
    pub channels: u16,
    pub frames: u64,
    frame_bytes: u16,
    position: u64,
}

pub struct WavChunk {
    pub bytes: Vec<u8>,
    pub start_frame: u64,
    pub end_frame: u64,
}

impl WavChunk {
    pub fn into_pcm16(self) -> Vec<i16> {
        self.bytes[HEADER_BYTES..]
            .as_chunks::<2>()
            .0
            .iter()
            .copied()
            .map(i16::from_le_bytes)
            .collect()
    }
}

impl Wav {
    pub fn open(path: &Path) -> io::Result<Self> {
        let metadata = path.metadata()?;
        if !metadata.is_file() {
            return Err(invalid("input must be a regular WAV file"));
        }
        let mut file = File::open(path)?;
        let file_bytes = file.metadata()?.len();
        let mut header = [0; 12];
        file.read_exact(&mut header)?;
        if &header[..4] != b"RIFF"
            || &header[8..] != b"WAVE"
            || u64::from(le32(&header[4..])) + 8 != file_bytes
        {
            return Err(invalid("invalid RIFF/WAVE header or file size"));
        }

        let mut format = None;
        let mut data = None;
        let mut offset = 12;
        while offset < file_bytes {
            let mut chunk = [0; 8];
            file.read_exact(&mut chunk)?;
            let size = u64::from(le32(&chunk[4..]));
            let payload = offset + 8;
            offset = payload + size + (size % 2);
            if offset > file_bytes {
                return Err(invalid("truncated WAV chunk or padding"));
            }
            match &chunk[..4] {
                b"fmt " => {
                    if size < 16 || format.is_some() {
                        return Err(invalid("invalid or duplicate WAV format chunk"));
                    }
                    let mut bytes = [0; 16];
                    file.read_exact(&mut bytes)?;
                    format = Some(bytes);
                }
                b"data" if data.is_some() => return Err(invalid("duplicate WAV data chunk")),
                b"data" => data = Some((payload, size)),
                _ => {}
            }
            file.seek(SeekFrom::Start(offset))?;
        }

        let format = format.ok_or_else(|| invalid("missing WAV format chunk"))?;
        let (data_start, data_bytes) = data.ok_or_else(|| invalid("missing WAV data chunk"))?;
        let channels = le16(&format[2..]);
        let sample_rate = le32(&format[4..]);
        let frame_bytes = le16(&format[12..]);
        if le16(&format) != 1 || le16(&format[14..]) != 16 {
            return Err(invalid("WAV must use 16-bit integer PCM"));
        }
        if channels == 0
            || sample_rate == 0
            || channels.checked_mul(2) != Some(frame_bytes)
            || sample_rate.checked_mul(u32::from(frame_bytes)) != Some(le32(&format[8..]))
        {
            return Err(invalid(
                "invalid WAV sample rate, channel count, or frame size",
            ));
        }
        let frame_size = u64::from(frame_bytes);
        if data_bytes == 0 || data_bytes % frame_size != 0 {
            return Err(invalid(
                "WAV data must contain complete, nonempty PCM frames",
            ));
        }

        file.seek(SeekFrom::Start(data_start))?;
        Ok(Self {
            file,
            file_bytes,
            sample_rate,
            channels,
            frames: data_bytes / frame_size,
            frame_bytes,
            position: 0,
        })
    }

    pub fn chunk_frames(&self, seconds: u32, max_wav_bytes: usize) -> io::Result<u64> {
        let frames = u64::from(seconds) * u64::from(self.sample_rate);
        let max_frames = max_wav_bytes.saturating_sub(HEADER_BYTES) / usize::from(self.frame_bytes);
        if frames == 0 || frames > max_frames as u64 {
            return Err(invalid(
                "chunk_seconds exceeds the WAV upload budget for this format",
            ));
        }
        Ok(frames)
    }

    pub fn next_chunk(&mut self, chunk_frames: u64) -> io::Result<Option<WavChunk>> {
        let start_frame = self.position;
        if start_frame == self.frames {
            return Ok(None);
        }
        let frames = chunk_frames.min(self.frames - start_frame);
        let data_bytes = (frames * u64::from(self.frame_bytes)) as u32;
        let mut bytes = Vec::with_capacity(HEADER_BYTES + data_bytes as usize);
        bytes.extend_from_slice(b"RIFF");
        bytes.extend_from_slice(&(36 + data_bytes).to_le_bytes());
        bytes.extend_from_slice(b"WAVEfmt ");
        bytes.extend_from_slice(&16u32.to_le_bytes());
        bytes.extend_from_slice(&1u16.to_le_bytes());
        bytes.extend_from_slice(&self.channels.to_le_bytes());
        bytes.extend_from_slice(&self.sample_rate.to_le_bytes());
        bytes.extend_from_slice(&(self.sample_rate * u32::from(self.frame_bytes)).to_le_bytes());
        bytes.extend_from_slice(&self.frame_bytes.to_le_bytes());
        bytes.extend_from_slice(&16u16.to_le_bytes());
        bytes.extend_from_slice(b"data");
        bytes.extend_from_slice(&data_bytes.to_le_bytes());
        bytes.resize(HEADER_BYTES + data_bytes as usize, 0);
        self.file.read_exact(&mut bytes[HEADER_BYTES..])?;
        self.position += frames;
        Ok(Some(WavChunk {
            bytes,
            start_frame,
            end_frame: self.position,
        }))
    }

    pub fn millis(&self, frames: u64) -> u64 {
        frames * 1000 / u64::from(self.sample_rate)
    }
}

fn le16(bytes: &[u8]) -> u16 {
    u16::from_le_bytes([bytes[0], bytes[1]])
}

fn le32(bytes: &[u8]) -> u32 {
    u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]])
}

fn invalid(message: &'static str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    #[test]
    fn copies_pcm_frames_into_contiguous_chunks_and_keeps_the_tail() {
        let samples = [1u8, 0, 2, 0, 3, 0, 4, 0];
        let mut parts = b"WAVEJUNK\x01\0\0\0x\0fmt \x10\0\0\0".to_vec();
        parts.extend_from_slice(&[1, 0, 1, 0, 3, 0, 0, 0, 6, 0, 0, 0, 2, 0, 16, 0]);
        parts.extend_from_slice(b"data\x08\0\0\0");
        parts.extend_from_slice(&samples);
        let mut file = tempfile::NamedTempFile::new().unwrap();
        file.write_all(b"RIFF").unwrap();
        file.write_all(&(parts.len() as u32).to_le_bytes()).unwrap();
        file.write_all(&parts).unwrap();

        let mut wav = Wav::open(file.path()).unwrap();
        let frames = wav.chunk_frames(1, 50).unwrap();
        assert!(wav.chunk_frames(1, 49).is_err());
        let first = wav.next_chunk(frames).unwrap().unwrap();
        let last = wav.next_chunk(frames).unwrap().unwrap();
        assert_eq!((first.start_frame, first.end_frame), (0, 3));
        assert_eq!((last.start_frame, last.end_frame), (3, 4));
        assert_eq!(wav.millis(first.end_frame), 1000);
        assert_eq!(wav.millis(last.end_frame), 1333);
        assert_eq!(&first.bytes[HEADER_BYTES..], &samples[..6]);
        assert_eq!(&last.bytes[HEADER_BYTES..], &samples[6..]);
        assert_eq!(le32(&first.bytes[4..]), 42);
        assert_eq!(le32(&last.bytes[40..]), 2);
        assert!(wav.next_chunk(frames).unwrap().is_none());
    }
}
