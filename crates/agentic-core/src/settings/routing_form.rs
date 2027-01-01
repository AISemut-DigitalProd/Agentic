use serde::{Deserialize, Serialize};

use super::agent_settings::AgentSettings;
use super::models_form::{ModelEntryForm, ModelEntryView, apply_models_list, models_view};
use super::secrets::Secrets;
use crate::llm::normalize_global_effort;

pub const SWITCH_MODES: [&str; 3] = ["priority_round_robin", "round_robin", "priority"];
pub const EFFORT_LEVELS: [&str; 5] = ["", "low", "medium", "high", "max"];

#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct RoutingForm {
    pub switch_mode: Option<String>,
    pub reasoning_effort: Option<String>,
    pub context_compress: Option<bool>,
    pub models: Option<Vec<ModelEntryForm>>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RoutingView {
    pub switch_mode: String,
    pub switch_modes: Vec<&'static str>,
    pub reasoning_effort: String,
    pub effort_levels: Vec<&'static str>,
    pub context_compress: bool,
    pub models: Vec<ModelEntryView>,
}

impl RoutingView {
    pub fn from_settings(settings: &AgentSettings, secrets: &Secrets) -> Self {
        Self {
            switch_mode: normalize_switch_mode(&settings.ai_switch_mode).to_string(),
            switch_modes: SWITCH_MODES.to_vec(),
            reasoning_effort: normalize_effort_setting(&settings.agent_reasoning_effort)
                .to_string(),
            effort_levels: EFFORT_LEVELS.to_vec(),
            context_compress: settings.agent_context_compress,
            models: models_view(settings, secrets),
        }
    }
}

impl RoutingForm {
    pub fn active_models(&self) -> Option<&[ModelEntryForm]> {
        self.models.as_deref().filter(|items| !items.is_empty())
    }

    pub fn apply_options(&self, settings: &mut AgentSettings) {
        if let Some(mode) = &self.switch_mode {
            settings.ai_switch_mode = normalize_switch_mode(mode).to_string();
        }
        if let Some(effort) = &self.reasoning_effort {
            settings.agent_reasoning_effort = normalize_effort_setting(effort).to_string();
        }
        if let Some(enabled) = self.context_compress {
            settings.agent_context_compress = enabled;
        }
    }

    pub fn apply_models(
        &self,
        fallback_base: &str,
        fallback_key: &str,
        settings: &mut AgentSettings,
        secrets: &mut Secrets,
    ) -> bool {
        let Some(entries) = self.active_models() else {
            return false;
        };
        apply_models_list(entries, fallback_base, fallback_key, settings, secrets);
        true
    }
}

pub fn normalize_switch_mode(raw: &str) -> &'static str {
    let trimmed = raw.trim();
    SWITCH_MODES
        .into_iter()
        .find(|mode| *mode == trimmed)
        .unwrap_or(SWITCH_MODES[0])
}

pub fn normalize_effort_setting(raw: &str) -> &'static str {
    normalize_global_effort(raw).unwrap_or("")
}
