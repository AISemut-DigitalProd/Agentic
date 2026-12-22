pub const TRANSCRIBE_INSTALL_HINT: &str = "Transcribing audio needs whisper.cpp and ffmpeg, and they are not both installed. Install ffmpeg (sudo apt install ffmpeg), build whisper.cpp so that 'whisper-cli' is on PATH, then set AGENTIC_WHISPER_MODEL to a local ggml model file. Nothing is downloaded automatically.";

pub trait AudioTranscriber: Send + Sync {
    fn transcribe(&self, source: &str) -> Result<String, String>;
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Canned(Result<String, String>);

    impl AudioTranscriber for Canned {
        fn transcribe(&self, _source: &str) -> Result<String, String> {
            self.0.clone()
        }
    }

    #[test]
    fn port_returns_text_or_error() {
        let ok = Canned(Ok("[00:00-00:30] hi".into()));
        assert_eq!(ok.transcribe("a.mp3").unwrap(), "[00:00-00:30] hi");
        let missing = Canned(Err(TRANSCRIBE_INSTALL_HINT.into()));
        assert!(missing.transcribe("a.mp3").unwrap_err().contains("whisper"));
    }
}
