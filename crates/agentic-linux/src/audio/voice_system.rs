use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use crate::private_temp::{create_private_dir, remove_file_and_private_parent};

use super::detect::path_dirs;
use super::piper::{PiperTts, VOICE_ENV};
use super::player::find_player;
use super::tts::{AudioPlayer, SpeechRunner};

const WAV_DIR_PREFIX: &str = "agentic-speech-";
const WAV_FILE_NAME: &str = "speech";
const WAV_EXTENSION: &str = "wav";
const NO_PLAYER: &str = "No audio player found (pw-play, paplay or aplay).";
const SYNTH_FAILED: &str = "Piper failed to synthesize speech.";
const PLAYBACK_FAILED: &str = "Audio playback failed.";

pub struct SystemSpeechRunner;

impl SpeechRunner for SystemSpeechRunner {
    fn run_with_stdin(&self, program: &Path, args: &[String], input: &str) -> Result<(), String> {
        let mut child = Command::new(program)
            .args(args)
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|error| format!("Failed to launch {}: {error}", program.display()))?;
        if let Some(mut stdin) = child.stdin.take() {
            stdin
                .write_all(input.as_bytes())
                .map_err(|error| error.to_string())?;
        }
        let status = child.wait().map_err(|error| error.to_string())?;
        status.success().then_some(()).ok_or(SYNTH_FAILED.into())
    }

    fn temp_wav_path(&self) -> Result<PathBuf, String> {
        let dir = create_private_dir(WAV_DIR_PREFIX)?;
        Ok(dir.join(format!("{WAV_FILE_NAME}.{WAV_EXTENSION}")))
    }

    fn remove_file(&self, path: &Path) {
        remove_file_and_private_parent(path, WAV_DIR_PREFIX);
    }
}

pub struct SystemAudioPlayer {
    dirs: Vec<PathBuf>,
}

impl SystemAudioPlayer {
    pub fn new(dirs: Vec<PathBuf>) -> Self {
        Self { dirs }
    }
}

impl AudioPlayer for SystemAudioPlayer {
    fn play(&self, wav: &Path) -> Result<(), String> {
        let program = find_player(&self.dirs).ok_or(NO_PLAYER)?;
        let status = Command::new(&program)
            .arg(wav)
            .stdin(Stdio::null())
            .status()
            .map_err(|error| format!("Failed to launch {}: {error}", program.display()))?;
        status.success().then_some(()).ok_or(PLAYBACK_FAILED.into())
    }
}

pub fn system_path_dirs() -> Vec<PathBuf> {
    std::env::var("PATH")
        .map(|value| path_dirs(&value))
        .unwrap_or_default()
}

pub fn system_piper() -> PiperTts<SystemSpeechRunner, SystemAudioPlayer> {
    let dirs = system_path_dirs();
    let voice = std::env::var_os(VOICE_ENV).map(PathBuf::from);
    PiperTts::new(
        SystemSpeechRunner,
        SystemAudioPlayer::new(dirs.clone()),
        dirs,
        voice,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::PermissionsExt;

    #[test]
    fn wav_lives_in_a_private_directory_removed_with_the_file() {
        let runner = SystemSpeechRunner;
        let wav = runner.temp_wav_path().unwrap();
        let dir = wav.parent().unwrap().to_path_buf();
        assert_eq!(
            std::fs::metadata(&dir).unwrap().permissions().mode() & 0o777,
            0o700
        );
        assert_ne!(wav, runner.temp_wav_path().unwrap());
        std::fs::write(&wav, b"riff").unwrap();
        runner.remove_file(&wav);
        assert!(!dir.exists());
    }
}
