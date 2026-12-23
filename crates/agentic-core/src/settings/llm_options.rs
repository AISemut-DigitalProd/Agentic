use serde::{Deserialize, Serialize};

use super::agent_settings::AgentSettings;
use crate::llm::{MixtureConfig, SavingPolicy};

#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct LlmOptionsForm {
    pub saving_mode: Option<bool>,
    pub saving_local_model: Option<String>,
    pub saving_cheap_model: Option<String>,
    pub mixture: Option<MixtureConfig>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LlmOptionsView {
    pub saving_mode: bool,
    pub saving_local_model: String,
    pub saving_cheap_model: String,
    pub mixture: MixtureConfig,
}

impl LlmOptionsView {
    pub fn from_settings(settings: &AgentSettings) -> Self {
        Self {
            saving_mode: settings.agent_saving_mode,
            saving_local_model: settings.agent_saving_local_model.clone(),
            saving_cheap_model: settings.agent_saving_cheap_model.clone(),
            mixture: settings.agent_mixture.clone(),
        }
    }
}

impl LlmOptionsForm {
    pub fn apply(&self, settings: &mut AgentSettings) {
        if let Some(enabled) = self.saving_mode {
            settings.agent_saving_mode = enabled;
        }
        if let Some(label) = &self.saving_local_model {
            settings.agent_saving_local_model = label.trim().to_string();
        }
        if let Some(label) = &self.saving_cheap_model {
            settings.agent_saving_cheap_model = label.trim().to_string();
        }
        if let Some(mixture) = &self.mixture {
            settings.agent_mixture = mixture.clone();
        }
    }
}

pub fn saving_policy(settings: &AgentSettings) -> SavingPolicy {
    SavingPolicy {
        enabled: settings.agent_saving_mode,
        local_model_label: settings.agent_saving_local_model.clone(),
        cheap_model_label: settings.agent_saving_cheap_model.clone(),
        ..SavingPolicy::default()
    }
}
