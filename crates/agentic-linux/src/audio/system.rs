use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{SystemTime, UNIX_EPOCH};

use super::commands::{SEGMENT_EXTENSION, SEGMENT_PREFIX};
use super::detect::path_dirs;
use super::pipeline::{AudioProcess, MODEL_ENV, WhisperTranscriber};

const WORKDIR_PREFIX: &str = "agentic-transcribe-";

pub struct SystemAudioProcess;

impl AudioProcess for SystemAudioProcess {
    fn run(&self, program: &Path, args: &[String]) -> Result<String, String> {
        let output = Command::new(program)
            .args(args)
            .stdin(Stdio::null())
            .output()
            .map_err(|error| format!("Failed to launch {}: {error}", program.display()))?;
        if !output.status.success() {
            return Err(String::from_utf8_lossy(&output.stderr).trim().to_string());
        }
        Ok(String::from_utf8_lossy(&output.stdout).into_owned())
    }

    fn create_workdir(&self) -> Result<PathBuf, String> {
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|elapsed| elapsed.as_nanos())
            .unwrap_or_default();
        let dir = std::env::temp_dir().join(format!("{WORKDIR_PREFIX}{stamp}"));
        std::fs::create_dir_all(&dir).map_err(|error| error.to_string())?;
        Ok(dir)
    }

    fn list_segments(&self, workdir: &Path) -> Vec<PathBuf> {
        let Ok(entries) = std::fs::read_dir(workdir) else {
            return Vec::new();
        };
        let mut segments: Vec<PathBuf> = entries
            .filter_map(Result::ok)
            .map(|entry| entry.path())
            .filter(|path| is_segment(path))
            .collect();
        segments.sort();
        segments
    }

    fn remove_workdir(&self, workdir: &Path) {
        let _ = std::fs::remove_dir_all(workdir);
    }
}

fn is_segment(path: &Path) -> bool {
    let named = path
        .file_name()
        .and_then(|name| name.to_str())
        .is_some_and(|name| name.starts_with(SEGMENT_PREFIX));
    named && path.extension().is_some_and(|ext| ext == SEGMENT_EXTENSION)
}

pub fn resolve_model(env_override: Option<OsString>, configured: &str) -> Option<PathBuf> {
    let configured = configured.trim();
    env_override
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
        .or_else(|| (!configured.is_empty()).then(|| PathBuf::from(configured)))
}

pub fn system_transcriber(configured_model: &str) -> WhisperTranscriber<SystemAudioProcess> {
    let dirs = std::env::var("PATH")
        .map(|value| path_dirs(&value))
        .unwrap_or_default();
    let model = resolve_model(std::env::var_os(MODEL_ENV), configured_model);
    WhisperTranscriber::new(SystemAudioProcess, dirs, model)
}
