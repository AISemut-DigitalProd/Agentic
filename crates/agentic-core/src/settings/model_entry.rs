use std::fmt;

use serde::{Deserialize, Serialize};

use super::agent_settings::AgentSettings;
use super::extra_keys::extra_key_references;
use super::secrets::{Secrets, secret_key_for};
use crate::llm::ModelSpec;

const REDACTED: &str = "[REDACTED]";

#[derive(Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct ModelEntryForm {
    pub original: String,
    pub label: String,
    pub base_url: String,
    pub model: String,
    pub api_key: String,
}

impl fmt::Debug for ModelEntryForm {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("ModelEntryForm")
            .field("original", &self.original)
            .field("label", &self.label)
            .field("base_url", &self.base_url)
            .field("model", &self.model)
            .field("api_key", &REDACTED)
            .finish()
    }
}

impl ModelEntryForm {
    pub fn display_label(&self) -> String {
        let label = self.label.trim();
        if label.is_empty() {
            self.model.trim().to_string()
        } else {
            label.to_string()
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ModelRow {
    pub label: String,
    pub base_url: String,
    pub model: String,
    pub key_saved: bool,
    pub backup_keys: usize,
    pub primary: bool,
    pub free: bool,
}

pub fn roster_rows(settings: &AgentSettings, secrets: &Secrets) -> Vec<ModelRow> {
    settings
        .models
        .iter()
        .filter(|model| model.is_configured())
        .enumerate()
        .map(|(index, model)| model_row(settings, secrets, model, index == 0))
        .collect()
}

fn model_row(
    settings: &AgentSettings,
    secrets: &Secrets,
    model: &ModelSpec,
    primary: bool,
) -> ModelRow {
    let label = model.display_label().to_string();
    ModelRow {
        key_saved: secrets.get(&secret_key_for(model)).is_some(),
        backup_keys: extra_key_references(settings, &label).len(),
        label,
        base_url: model.base_url.clone(),
        model: model.model.clone(),
        primary,
        free: model.is_free_tier(),
    }
}
