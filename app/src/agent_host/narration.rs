use std::sync::{Arc, Mutex, PoisonError};

use agentic_core::parental::{ProfileKind, ProfileStore};
use agentic_core::settings::{AppPaths, load_settings};
use agentic_core::tools::{describe_action, tool_name};
use agentic_linux::audio::{Narrator, SystemClock, TtsPort, system_piper};
use serde_json::Value;

pub struct Narration {
    narrator: Mutex<Narrator<SystemClock>>,
    tts: Arc<dyn TtsPort>,
    paths: AppPaths,
}

impl Narration {
    pub fn system(paths: AppPaths) -> Self {
        Self {
            narrator: Mutex::new(Narrator::new(SystemClock)),
            tts: Arc::new(system_piper()),
            paths,
        }
    }

    pub fn announce(&self, action: &Value) {
        if !self.enabled() || self.child_profile_active() {
            return;
        }
        let description = format!("{} {}", tool_name(action), describe_action(action));
        let sentence = self
            .narrator
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .narrate(&description);
        let Some(sentence) = sentence else {
            return;
        };
        let tts = Arc::clone(&self.tts);
        std::thread::spawn(move || {
            let _ = tts.speak(&sentence);
        });
    }

    fn enabled(&self) -> bool {
        load_settings(&self.paths).agent_voice_narration
    }

    fn child_profile_active(&self) -> bool {
        ProfileStore::open(&self.paths).active() == ProfileKind::Child
    }
}
