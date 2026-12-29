use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::Mutex;

use super::recorder_commands::select_recorder;
use super::voice::VoiceRecorder;
use crate::private_temp::{create_private_dir, remove_file_and_private_parent};

const CLIP_DIR_PREFIX: &str = "agentic-voice-";
const CLIP_FILE_NAME: &str = "clip";
const CLIP_EXTENSION: &str = "wav";
const INTERRUPT_PROGRAM: &str = "kill";
const INTERRUPT_FLAG: &str = "-INT";
const NO_RECORDER: &str = "No audio recorder found (pw-record or arecord).";
const NOT_RECORDING: &str = "No recording is in progress.";
const ALREADY_RECORDING: &str = "A recording is already in progress.";

struct ActiveRecording {
    child: Child,
    output: PathBuf,
}

pub struct SystemVoiceRecorder {
    dirs: Vec<PathBuf>,
    active: Mutex<Option<ActiveRecording>>,
}

impl SystemVoiceRecorder {
    pub fn new(dirs: Vec<PathBuf>) -> Self {
        Self {
            dirs,
            active: Mutex::new(None),
        }
    }

    fn clip_path() -> Result<PathBuf, String> {
        let dir = create_private_dir(CLIP_DIR_PREFIX)?;
        Ok(dir.join(format!("{CLIP_FILE_NAME}.{CLIP_EXTENSION}")))
    }

    fn spawn_recorder(&self, output: &Path) -> Result<Child, String> {
        let command = select_recorder(&self.dirs, output).ok_or(NO_RECORDER)?;
        Command::new(&command.program)
            .args(&command.args)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|error| format!("Failed to launch {}: {error}", command.program.display()))
    }
}

impl VoiceRecorder for SystemVoiceRecorder {
    fn start(&self) -> Result<(), String> {
        let mut active = self.active.lock().map_err(|error| error.to_string())?;
        if active.is_some() {
            return Err(ALREADY_RECORDING.into());
        }
        let output = Self::clip_path()?;
        let child = self
            .spawn_recorder(&output)
            .inspect_err(|_| remove_file_and_private_parent(&output, CLIP_DIR_PREFIX))?;
        *active = Some(ActiveRecording { child, output });
        Ok(())
    }

    fn stop(&self) -> Result<PathBuf, String> {
        let mut active = self.active.lock().map_err(|error| error.to_string())?;
        let mut recording = active.take().ok_or(NOT_RECORDING)?;
        let _ = Command::new(INTERRUPT_PROGRAM)
            .args([INTERRUPT_FLAG, &recording.child.id().to_string()])
            .status();
        recording.child.wait().map_err(|error| error.to_string())?;
        Ok(recording.output)
    }

    fn discard(&self, path: &Path) {
        remove_file_and_private_parent(path, CLIP_DIR_PREFIX);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn start_fails_without_any_recorder_binary() {
        let recorder = SystemVoiceRecorder::new(Vec::new());
        assert_eq!(recorder.start().unwrap_err(), NO_RECORDER);
    }

    #[test]
    fn stop_fails_when_nothing_is_recording() {
        let recorder = SystemVoiceRecorder::new(Vec::new());
        assert_eq!(recorder.stop().unwrap_err(), NOT_RECORDING);
    }

    #[test]
    fn discard_removes_the_clip() {
        let dir = tempfile::tempdir().unwrap();
        let clip = dir.path().join("clip.wav");
        std::fs::write(&clip, "").unwrap();
        SystemVoiceRecorder::new(Vec::new()).discard(&clip);
        assert!(!clip.exists());
    }
}
