use std::collections::HashMap;
use std::fmt;

use serde::{Deserialize, Serialize};

use super::agent_settings::AgentSettings;
use super::form_checks::has_allowed_scheme;
use super::secrets::{Secrets, secret_key_for};
use crate::llm::{ModelSpec, normalize_effort};
use crate::ui_text::{BASE_URL_REQUIRED_ERROR, BASE_URL_SCHEME_ERROR};

const NO_EFFORT_TAG: &str = "noeffort";
const REDACTED: &str = "[REDACTED]";

#[derive(Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct ModelEntryForm {
    pub label: String,
    pub base_url: String,
    pub model: String,
    pub api_key: String,
    pub vision: bool,
    pub effort: String,
    pub context_tokens: u32,
}

impl fmt::Debug for ModelEntryForm {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ModelEntryForm")
            .field("label", &self.label)
            .field("base_url", &self.base_url)
            .field("model", &self.model)
            .field("api_key", &REDACTED)
            .field("vision", &self.vision)
            .field("effort", &self.effort)
            .finish()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ModelEntryView {
    pub label: String,
    pub base_url: String,
    pub model: String,
    pub api_key_saved: bool,
    pub vision: bool,
    pub effort: String,
    pub context_tokens: u32,
}

pub fn extract_model_effort(tags: &str) -> String {
    for part in tags.split([',', ';', ' ']) {
        let token = part.trim();
        if token.eq_ignore_ascii_case(NO_EFFORT_TAG) {
            return NO_EFFORT_TAG.to_string();
        }
        if let Some((key, value)) = token.split_once('=')
            && is_effort_key(key)
            && let Some(norm) = normalize_effort(value)
        {
            return if norm == "xhigh" { "max" } else { norm }.to_string();
        }
    }
    String::new()
}

pub fn apply_model_effort(existing_tags: &str, effort: &str) -> String {
    let mut kept: Vec<String> = existing_tags
        .split([',', ';'])
        .map(str::trim)
        .filter(|part| !part.is_empty() && !is_effort_token(part))
        .map(str::to_string)
        .collect();
    let trimmed = effort.trim().to_ascii_lowercase();
    if trimmed == NO_EFFORT_TAG {
        kept.push(NO_EFFORT_TAG.to_string());
    } else if let Some(norm) = normalize_effort(&trimmed) {
        let value = if norm == "xhigh" { "max" } else { norm };
        kept.push(format!("effort={value}"));
    }
    kept.join(",")
}

fn is_effort_key(key: &str) -> bool {
    key.trim().eq_ignore_ascii_case("effort") || key.trim().eq_ignore_ascii_case("reasoning")
}

fn is_effort_token(token: &str) -> bool {
    token.eq_ignore_ascii_case(NO_EFFORT_TAG)
        || token.split_once('=').is_some_and(|(k, _)| is_effort_key(k))
}

pub fn models_view(settings: &AgentSettings, secrets: &Secrets) -> Vec<ModelEntryView> {
    settings
        .models
        .iter()
        .filter(|spec| spec.is_configured())
        .map(|spec| ModelEntryView {
            label: spec.display_label().to_string(),
            base_url: spec.base_url.clone(),
            model: spec.model.clone(),
            api_key_saved: secrets.get(&secret_key_for(spec)).is_some()
                || !spec.api_key.is_empty(),
            vision: spec.vision,
            effort: extract_model_effort(&spec.tags),
            context_tokens: spec.context_tokens,
        })
        .collect()
}

pub fn validate_models_list(entries: &[ModelEntryForm]) -> Result<(), &'static str> {
    for entry in entries {
        let base_url = entry.base_url.trim();
        if base_url.is_empty() {
            return Err(BASE_URL_REQUIRED_ERROR);
        }
        if !has_allowed_scheme(base_url) {
            return Err(BASE_URL_SCHEME_ERROR);
        }
    }
    Ok(())
}

pub fn apply_models_list(
    entries: &[ModelEntryForm],
    fallback_base: &str,
    fallback_key: &str,
    settings: &mut AgentSettings,
    secrets: &mut Secrets,
) {
    let by_label: HashMap<String, ModelSpec> = settings
        .models
        .iter()
        .map(|spec| (spec.display_label().to_string(), spec.clone()))
        .collect();
    let by_base: HashMap<String, String> = settings
        .models
        .iter()
        .filter(|spec| !spec.api_key.is_empty())
        .map(|spec| (normalize_base(&spec.base_url), spec.api_key.clone()))
        .collect();
    for old in &settings.models {
        secrets.set(secret_key_for(old), String::new());
    }
    let fb_base = normalize_base(fallback_base);
    let fb_key = fallback_key.trim();
    settings.models = entries
        .iter()
        .map(|entry| build_spec(entry, &fb_base, fb_key, &by_label, &by_base))
        .collect();
}

fn build_spec(
    entry: &ModelEntryForm,
    fb_base: &str,
    fb_key: &str,
    by_label: &HashMap<String, ModelSpec>,
    by_base: &HashMap<String, String>,
) -> ModelSpec {
    let base_url = entry.base_url.trim().trim_end_matches('/').to_string();
    let model = entry.model.trim().to_string();
    let label = if entry.label.trim().is_empty() { model.clone() } else { entry.label.trim().to_string() };
    let previous = by_label.get(&label);
    let norm = normalize_base(&base_url);
    let explicit = entry.api_key.trim();
    let api_key = if !explicit.is_empty() {
        explicit.to_string()
    } else if !fb_key.is_empty() && (fb_base.is_empty() || norm == fb_base) {
        fb_key.to_string()
    } else if let Some(prev) = previous.filter(|m| !m.api_key.is_empty()) {
        prev.api_key.clone()
    } else {
        by_base.get(&norm).cloned().unwrap_or_default()
    };
    ModelSpec {
        label,
        base_url,
        model,
        api_key,
        context_tokens: entry.context_tokens,
        vision: entry.vision,
        tags: apply_model_effort(previous.map_or("", |m| m.tags.as_str()), &entry.effort),
    }
}

pub fn normalize_base(url: &str) -> String {
    url.trim().trim_end_matches('/').to_ascii_lowercase()
}
