use std::path::Path;

use serde::{Deserialize, Serialize};

use super::agent_settings::AgentSettings;
use crate::ui_text::WHISPER_MODEL_ERROR;

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct VoiceForm {
    pub whisper_model: String,
    pub voice_narration: bool,
}

impl VoiceForm {
    pub fn from_settings(settings: &AgentSettings) -> Self {
        Self {
            whisper_model: settings.whisper_model.clone(),
            voice_narration: settings.agent_voice_narration,
        }
    }

    pub fn validate(&self) -> Result<(), &'static str> {
        let model = self.whisper_model.trim();
        if model.is_empty() || Path::new(model).is_file() {
            return Ok(());
        }
        Err(WHISPER_MODEL_ERROR)
    }

    pub fn apply(&self, settings: &mut AgentSettings) {
        settings.whisper_model = self.whisper_model.trim().to_string();
        settings.agent_voice_narration = self.voice_narration;
    }
}
