use crate::{config::RunConfig, wav::Wav};
use serde::{Deserialize, Serialize};
use std::{io, path::Path, process::Command, time::Duration};
use tempfile::NamedTempFile;

#[derive(Serialize)]
pub struct Report<'a> {
    pub schema_version: u32,
    pub run_config: &'a RunConfig,
    pub metadata: Metadata<'a>,
    pub transcription: Transcript,
}

#[derive(Serialize)]
pub struct Metadata<'a> {
    pub input: Input,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub preprocess: Option<crate::preprocess::Mode>,
    pub host: Host,
    pub connector: Connector<'a>,
    pub performance: Performance,
    pub timing_source: &'static str,
}

#[derive(Serialize)]
pub struct Input {
    file_name: String,
    bytes: u64,
    sample_frames: u64,
    duration_ms: u64,
    sample_rate_hz: u32,
    channels: u16,
    encoding: &'static str,
}

impl Input {
    pub fn new(path: &Path, wav: &Wav) -> Self {
        Self {
            file_name: path
                .file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .into_owned(),
            bytes: wav.file_bytes,
            sample_frames: wav.frames,
            duration_ms: wav.millis(wav.frames),
            sample_rate_hz: wav.sample_rate,
            channels: wav.channels,
            encoding: "pcm_s16le",
        }
    }
}

#[derive(Serialize)]
pub struct Host {
    model: Option<String>,
    chip: Option<String>,
    macos: Option<String>,
    macos_build: Option<String>,
    cpu_cores: Option<u32>,
    gpu_cores: Option<u32>,
    memory_gib: Option<u32>,
}

impl Host {
    pub fn collect() -> Self {
        let profile = output(
            "/usr/sbin/system_profiler",
            &["SPHardwareDataType", "SPDisplaysDataType"],
        )
        .unwrap_or_default();
        let mut core_counts = profile.lines().filter_map(|line| {
            line.trim()
                .strip_prefix("Total Number of Cores:")?
                .split_whitespace()
                .next()?
                .parse()
                .ok()
        });
        Self {
            model: property(&profile, "Model Identifier:"),
            chip: property(&profile, "Chip:"),
            macos: output("/usr/bin/sw_vers", &["-productVersion"]),
            macos_build: output("/usr/bin/sw_vers", &["-buildVersion"]),
            cpu_cores: core_counts.next(),
            gpu_cores: core_counts.next(),
            memory_gib: property(&profile, "Memory:")
                .and_then(|value| value.strip_suffix(" GB")?.parse().ok()),
        }
    }
}

fn output(command: &str, args: &[&str]) -> Option<String> {
    let output = Command::new(command)
        .args(args)
        .env("LC_ALL", "C")
        .output()
        .ok()?;
    output
        .status
        .success()
        .then(|| String::from_utf8_lossy(&output.stdout).trim().to_owned())
}

fn property(data: &str, key: &str) -> Option<String> {
    data.lines()
        .find_map(|line| Some(line.trim().strip_prefix(key)?.trim().to_owned()))
}

#[derive(Serialize)]
pub struct Connector<'a> {
    pub backend: &'static str,
    pub api: &'static str,
    pub omlx_version: Option<String>,
    pub alt_ai_version: &'static str,
    pub alt_ai_revision: Option<&'static str>,
    pub effective_model: Option<String>,
    pub sent_options: SentOptions<'a>,
}

#[derive(Serialize)]
pub struct SentOptions<'a> {
    pub model: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub language: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prompt: Option<&'a str>,
}

pub fn alt_ai_version() -> &'static str {
    include_str!("../Cargo.lock")
        .split("[[package]]")
        .find_map(|package| {
            package
                .trim_start()
                .strip_prefix("name = \"alt-ai\"\nversion = \"")
        })
        .and_then(|package| package.split('"').next())
        .expect("alt-ai must be present in Cargo.lock")
}

#[derive(Serialize)]
pub struct Performance {
    elapsed_ms: u128,
    real_time_factor: f64,
    model_load_state: &'static str,
}

impl Performance {
    pub fn new(elapsed: Duration, wav: &Wav) -> Self {
        Self {
            elapsed_ms: elapsed.as_millis(),
            real_time_factor: elapsed.as_secs_f64()
                / (wav.frames as f64 / f64::from(wav.sample_rate)),
            model_load_state: "unknown",
        }
    }
}

#[derive(Serialize)]
pub struct Transcript {
    pub text: String,
    pub chunks: Vec<TimedText>,
}

#[derive(Deserialize, Serialize)]
pub struct TimedText {
    pub start_ms: u64,
    pub end_ms: u64,
    pub text: String,
}

pub fn prepare_output(destination: &Path) -> io::Result<NamedTempFile> {
    match destination.symlink_metadata() {
        Ok(_) => {
            return Err(io::Error::new(
                io::ErrorKind::AlreadyExists,
                "output already exists",
            ));
        }
        Err(e) if e.kind() == io::ErrorKind::NotFound => {}
        Err(e) => return Err(e),
    }
    let parent = destination
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    NamedTempFile::new_in(parent)
}

pub fn publish(mut file: NamedTempFile, destination: &Path, report: &Report) -> Result<(), String> {
    serde_yaml::to_writer(file.as_file_mut(), report)
        .map_err(|e| format!("cannot write result YAML: {e}"))?;
    file.as_file()
        .sync_all()
        .map_err(|e| format!("cannot sync result YAML: {e}"))?;
    file.persist_noclobber(destination)
        .map_err(|e| format!("cannot publish result YAML: {}", e.error))?;
    Ok(())
}
