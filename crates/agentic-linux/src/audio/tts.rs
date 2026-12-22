use std::path::{Path, PathBuf};

pub trait TtsPort: Send + Sync {
    fn speak(&self, text: &str) -> Result<(), String>;
}

pub trait SpeechRunner: Send + Sync {
    fn run_with_stdin(&self, program: &Path, args: &[String], input: &str) -> Result<(), String>;
    fn temp_wav_path(&self) -> Result<PathBuf, String>;
    fn remove_file(&self, path: &Path);
}

pub trait AudioPlayer: Send + Sync {
    fn play(&self, wav: &Path) -> Result<(), String>;
}
