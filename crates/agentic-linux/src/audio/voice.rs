use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

use agentic_core::external::AudioTranscriber;

use super::tts::TtsPort;

const NO_RECORDING: &str = "Push-to-talk was released before it was pressed.";
const ALREADY_RECORDING: &str = "Push-to-talk is already recording.";
const EMPTY_TRANSCRIPT: &str = "No speech was recognised in the recording.";

pub trait VoiceRecorder: Send + Sync {
    fn start(&self) -> Result<(), String>;
    fn stop(&self) -> Result<PathBuf, String>;
    fn discard(&self, recording: &Path);
}

pub struct PushToTalk<R: VoiceRecorder, T: AudioTranscriber, S: TtsPort> {
    recorder: R,
    transcriber: T,
    speaker: S,
    recording: AtomicBool,
}

impl<R: VoiceRecorder, T: AudioTranscriber, S: TtsPort> PushToTalk<R, T, S> {
    pub fn new(recorder: R, transcriber: T, speaker: S) -> Self {
        Self {
            recorder,
            transcriber,
            speaker,
            recording: AtomicBool::new(false),
        }
    }

    pub fn press(&self) -> Result<(), String> {
        if self.recording.swap(true, Ordering::SeqCst) {
            return Err(ALREADY_RECORDING.into());
        }
        self.recorder.start().inspect_err(|_| {
            self.recording.store(false, Ordering::SeqCst);
        })
    }

    pub fn cancel(&self) -> Result<(), String> {
        if !self.recording.swap(false, Ordering::SeqCst) {
            return Ok(());
        }
        let recording = self.recorder.stop()?;
        self.recorder.discard(&recording);
        Ok(())
    }

    pub fn is_recording(&self) -> bool {
        self.recording.load(Ordering::SeqCst)
    }

    pub fn release(&self) -> Result<String, String> {
        if !self.recording.swap(false, Ordering::SeqCst) {
            return Err(NO_RECORDING.into());
        }
        let recording = self.recorder.stop()?;
        let transcript = self
            .transcriber
            .transcribe(&recording.display().to_string());
        self.recorder.discard(&recording);
        let text = transcript?;
        if text.trim().is_empty() {
            return Err(EMPTY_TRANSCRIPT.into());
        }
        Ok(text)
    }

    pub fn reply(&self, answer: &str) -> Result<(), String> {
        self.speaker.speak(answer)
    }

    pub fn turn(
        &self,
        respond: impl FnOnce(&str) -> Result<String, String>,
    ) -> Result<String, String> {
        let heard = self.release()?;
        let answer = respond(&heard)?;
        self.reply(&answer)?;
        Ok(answer)
    }
}
