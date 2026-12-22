use std::path::{Path, PathBuf};
use std::sync::Mutex;

use agentic_core::external::{AudioTranscriber, TRANSCRIBE_INSTALL_HINT};

use super::{AudioProcess, WhisperTranscriber};

struct FakeProcess {
    segments: Vec<PathBuf>,
    whisper_outputs: Mutex<Vec<String>>,
    calls: Mutex<Vec<String>>,
}

impl FakeProcess {
    fn new(segment_count: usize, outputs: &[&str]) -> Self {
        Self {
            segments: (0..segment_count)
                .map(|index| PathBuf::from(format!("/work/chunk_{index:05}.wav")))
                .collect(),
            whisper_outputs: Mutex::new(
                outputs.iter().rev().map(|text| text.to_string()).collect(),
            ),
            calls: Mutex::new(Vec::new()),
        }
    }
}

impl AudioProcess for &FakeProcess {
    fn run(&self, program: &Path, _args: &[String]) -> Result<String, String> {
        let name = program.file_name().unwrap().to_string_lossy().into_owned();
        self.calls.lock().unwrap().push(name.clone());
        if name == "ffmpeg" {
            return Ok(String::new());
        }
        Ok(self
            .whisper_outputs
            .lock()
            .unwrap()
            .pop()
            .unwrap_or_default())
    }

    fn create_workdir(&self) -> Result<PathBuf, String> {
        Ok(PathBuf::from("/work"))
    }

    fn list_segments(&self, _workdir: &Path) -> Vec<PathBuf> {
        self.segments.clone()
    }

    fn remove_workdir(&self, _workdir: &Path) {
        self.calls.lock().unwrap().push("cleanup".into());
    }
}

fn installed_dirs() -> (tempfile::TempDir, Vec<PathBuf>) {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("ffmpeg"), "").unwrap();
    std::fs::write(dir.path().join("whisper-cli"), "").unwrap();
    let dirs = vec![dir.path().to_path_buf()];
    (dir, dirs)
}

#[test]
fn transcribes_each_chunk_with_timestamps() {
    let fake = FakeProcess::new(2, &["First part.", "Second part."]);
    let (_keep, dirs) = installed_dirs();
    let transcriber = WhisperTranscriber::new(&fake, dirs, Some(PathBuf::from("/m.bin")));
    let text = transcriber.transcribe("talk.mp3").unwrap();
    assert_eq!(
        text,
        "[00:00-00:30] First part.\n[00:30-01:00] Second part."
    );
    assert_eq!(fake.calls.lock().unwrap().last().unwrap(), "cleanup");
}

#[test]
fn skips_silent_chunks_but_keeps_their_timestamps() {
    let fake = FakeProcess::new(2, &["[BLANK_AUDIO]", "Later words."]);
    let (_keep, dirs) = installed_dirs();
    let transcriber = WhisperTranscriber::new(&fake, dirs, Some(PathBuf::from("/m.bin")));
    assert_eq!(
        transcriber.transcribe("talk.mp3").unwrap(),
        "[00:30-01:00] Later words."
    );
}

#[test]
fn missing_binaries_return_install_hint_without_running() {
    let fake = FakeProcess::new(1, &["x"]);
    let transcriber = WhisperTranscriber::new(&fake, Vec::new(), Some(PathBuf::from("/m.bin")));
    assert_eq!(
        transcriber.transcribe("a.mp3").unwrap_err(),
        TRANSCRIBE_INSTALL_HINT
    );
    assert!(fake.calls.lock().unwrap().is_empty());
}

#[test]
fn missing_model_is_reported() {
    let fake = FakeProcess::new(1, &["x"]);
    let (_keep, dirs) = installed_dirs();
    let transcriber = WhisperTranscriber::new(&fake, dirs, None);
    assert!(
        transcriber
            .transcribe("a.mp3")
            .unwrap_err()
            .contains("AGENTIC_WHISPER_MODEL")
    );
}

#[test]
fn no_segments_is_an_error_and_cleans_up() {
    let fake = FakeProcess::new(0, &[]);
    let (_keep, dirs) = installed_dirs();
    let transcriber = WhisperTranscriber::new(&fake, dirs, Some(PathBuf::from("/m.bin")));
    assert!(
        transcriber
            .transcribe("a.mp3")
            .unwrap_err()
            .contains("no audio")
    );
    assert_eq!(fake.calls.lock().unwrap().last().unwrap(), "cleanup");
}
