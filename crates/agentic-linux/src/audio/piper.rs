use std::path::{Path, PathBuf};

use super::detect::find_binary;
use super::tts::{AudioPlayer, SpeechRunner, TtsPort};

pub const PIPER: &str = "piper";
pub const VOICE_ENV: &str = "AGENTIC_PIPER_VOICE";
const MODEL_FLAG: &str = "--model";
const OUTPUT_FLAG: &str = "--output_file";
const PIPER_MISSING: &str = "Piper is not installed. Install piper to read answers aloud.";
const VOICE_MISSING: &str = "Set AGENTIC_PIPER_VOICE to a local Piper voice model (.onnx) file.";
const NOTHING_TO_SAY: &str = "There is no text to speak.";

pub fn piper_args(voice: &Path, wav: &Path) -> Vec<String> {
    vec![
        MODEL_FLAG.into(),
        voice.display().to_string(),
        OUTPUT_FLAG.into(),
        wav.display().to_string(),
    ]
}

pub struct PiperTts<R: SpeechRunner, P: AudioPlayer> {
    runner: R,
    player: P,
    search_dirs: Vec<PathBuf>,
    voice: Option<PathBuf>,
}

impl<R: SpeechRunner, P: AudioPlayer> PiperTts<R, P> {
    pub fn new(runner: R, player: P, search_dirs: Vec<PathBuf>, voice: Option<PathBuf>) -> Self {
        Self {
            runner,
            player,
            search_dirs,
            voice,
        }
    }

    fn synthesize_and_play(
        &self,
        piper: &Path,
        voice: &Path,
        wav: &Path,
        text: &str,
    ) -> Result<(), String> {
        self.runner
            .run_with_stdin(piper, &piper_args(voice, wav), text)?;
        self.player.play(wav)
    }
}

impl<R: SpeechRunner, P: AudioPlayer> TtsPort for PiperTts<R, P> {
    fn speak(&self, text: &str) -> Result<(), String> {
        let text = text.trim();
        if text.is_empty() {
            return Err(NOTHING_TO_SAY.into());
        }
        let piper = find_binary(&self.search_dirs, PIPER).ok_or(PIPER_MISSING)?;
        let voice = self.voice.as_deref().ok_or(VOICE_MISSING)?;
        let wav = self.runner.temp_wav_path()?;
        let result = self.synthesize_and_play(&piper, voice, &wav, text);
        self.runner.remove_file(&wav);
        result
    }
}
