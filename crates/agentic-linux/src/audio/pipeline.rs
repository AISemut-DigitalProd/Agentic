use std::path::{Path, PathBuf};

use agentic_core::external::{AudioTranscriber, TRANSCRIBE_INSTALL_HINT};

use super::chunks::plan_chunks;
use super::commands::{ffmpeg_segment_args, whisper_args};
use super::detect::{FFMPEG, find_binary, find_whisper};
use super::format::format_line;
use super::parse::parse_whisper_output;

pub const MODEL_ENV: &str = "AGENTIC_WHISPER_MODEL";
const MODEL_MISSING: &str = "Set the Whisper model under Settings, Voice, or set AGENTIC_WHISPER_MODEL, to a local whisper.cpp ggml model file.";
const NO_AUDIO: &str = "ffmpeg produced no audio segments. The source may have no audio track.";
const NO_SPEECH: &str = "No speech was recognised in the audio.";

pub trait AudioProcess: Send + Sync {
    fn run(&self, program: &Path, args: &[String]) -> Result<String, String>;
    fn create_workdir(&self) -> Result<PathBuf, String>;
    fn list_segments(&self, workdir: &Path) -> Vec<PathBuf>;
    fn remove_workdir(&self, workdir: &Path);
}

pub struct WhisperTranscriber<P: AudioProcess> {
    process: P,
    search_dirs: Vec<PathBuf>,
    model: Option<PathBuf>,
}

impl<P: AudioProcess> WhisperTranscriber<P> {
    pub fn new(process: P, search_dirs: Vec<PathBuf>, model: Option<PathBuf>) -> Self {
        Self {
            process,
            search_dirs,
            model,
        }
    }

    fn transcribe_segments(
        &self,
        whisper: &Path,
        model: &Path,
        segments: &[PathBuf],
    ) -> Result<String, String> {
        let mut lines = Vec::new();
        for (chunk, segment) in plan_chunks(segments.len()).iter().zip(segments) {
            let raw = self.process.run(whisper, &whisper_args(model, segment))?;
            let text = parse_whisper_output(&raw);
            if !text.is_empty() {
                lines.push(format_line(chunk, &text));
            }
        }
        if lines.is_empty() {
            return Err(NO_SPEECH.into());
        }
        Ok(lines.join("\n"))
    }

    fn run_in_workdir(
        &self,
        source: &str,
        workdir: &Path,
        ffmpeg: &Path,
        whisper: &Path,
        model: &Path,
    ) -> Result<String, String> {
        self.process
            .run(ffmpeg, &ffmpeg_segment_args(source, workdir))?;
        let segments = self.process.list_segments(workdir);
        if segments.is_empty() {
            return Err(NO_AUDIO.into());
        }
        self.transcribe_segments(whisper, model, &segments)
    }
}

impl<P: AudioProcess> AudioTranscriber for WhisperTranscriber<P> {
    fn transcribe(&self, source: &str) -> Result<String, String> {
        let ffmpeg = find_binary(&self.search_dirs, FFMPEG);
        let whisper = find_whisper(&self.search_dirs);
        let (Some(ffmpeg), Some(whisper)) = (ffmpeg, whisper) else {
            return Err(TRANSCRIBE_INSTALL_HINT.into());
        };
        let model = self.model.as_deref().ok_or(MODEL_MISSING)?;
        let workdir = self.process.create_workdir()?;
        let result = self.run_in_workdir(source, &workdir, &ffmpeg, &whisper, model);
        self.process.remove_workdir(&workdir);
        result
    }
}
