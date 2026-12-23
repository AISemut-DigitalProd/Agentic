use std::sync::atomic::{AtomicU64, Ordering};

use agentic_core::external::AudioTranscriber;
use agentic_core::settings::{AppPaths, load_settings};
use agentic_linux::audio::{
    PiperTts, PushToTalk, SystemAudioPlayer, SystemSpeechRunner, SystemVoiceRecorder, plain_speech,
    system_path_dirs, system_piper, system_transcriber,
};

pub struct SettingsTranscriber {
    paths: AppPaths,
}

impl SettingsTranscriber {
    pub fn new(paths: AppPaths) -> Self {
        Self { paths }
    }
}

impl AudioTranscriber for SettingsTranscriber {
    fn transcribe(&self, source: &str) -> Result<String, String> {
        let model = load_settings(&self.paths).whisper_model;
        system_transcriber(&model).transcribe(source)
    }
}

type Talk = PushToTalk<
    SystemVoiceRecorder,
    SettingsTranscriber,
    PiperTts<SystemSpeechRunner, SystemAudioPlayer>,
>;

pub struct VoiceInput {
    talk: Talk,
    generation: AtomicU64,
}

impl VoiceInput {
    pub fn new(paths: AppPaths) -> Self {
        let talk = PushToTalk::new(
            SystemVoiceRecorder::new(system_path_dirs()),
            SettingsTranscriber::new(paths),
            system_piper(),
        );
        Self {
            talk,
            generation: AtomicU64::new(0),
        }
    }

    pub fn start(&self) -> Result<(), String> {
        self.talk.press()
    }

    pub fn finish(&self) -> Option<Result<String, String>> {
        let ticket = self.generation.load(Ordering::SeqCst);
        let result = self.talk.release().map(|text| plain_speech(&text));
        (self.generation.load(Ordering::SeqCst) == ticket).then_some(result)
    }

    pub fn cancel(&self) {
        self.generation.fetch_add(1, Ordering::SeqCst);
        let _ = self.talk.cancel();
    }
}
