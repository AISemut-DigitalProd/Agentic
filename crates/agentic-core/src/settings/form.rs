use std::fmt;

use serde::{Deserialize, Serialize};

use super::agent_settings::{AgentSettings, DEFAULT_PYTHON_MODE};
use super::secrets::{Secrets, secret_key_for};
use crate::llm::ModelSpec;
use crate::memory::EMBED_SECRET_KEY;

pub const SANDBOX_MODES: [&str; 3] = ["auto", "bwrap", "docker"];
pub const BASE_URL_REQUIRED_ERROR: &str = "URL model wajib diisi.";
pub const BASE_URL_SCHEME_ERROR: &str = "URL model harus diawali http:// atau https://.";
pub const EMBED_URL_SCHEME_ERROR: &str = "URL embeddings harus diawali http:// atau https://.";
pub const EMBED_PAIR_ERROR: &str =
    "Isi URL dan model embeddings bersamaan, atau kosongkan keduanya.";
pub const SANDBOX_MODE_ERROR: &str = "Mode sandbox harus auto, bwrap, atau docker.";
const LEGACY_LOCAL_MODE: &str = "local";
const LEGACY_LOCAL_TARGET: &str = "bwrap";
const ALLOWED_SCHEMES: [&str; 2] = ["http://", "https://"];
const REDACTED: &str = "[REDACTED]";

#[derive(Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct SettingsForm {
    pub label: String,
    pub base_url: String,
    pub model: String,
    pub api_key: String,
    pub sandbox_mode: String,
    pub auto_allow: bool,
    pub embed_base: String,
    pub embed_model: String,
    pub embed_api_key: String,
}

impl fmt::Debug for SettingsForm {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("SettingsForm")
            .field("label", &self.label)
            .field("base_url", &self.base_url)
            .field("model", &self.model)
            .field("api_key", &REDACTED)
            .field("sandbox_mode", &self.sandbox_mode)
            .field("auto_allow", &self.auto_allow)
            .field("embed_base", &self.embed_base)
            .field("embed_model", &self.embed_model)
            .field("embed_api_key", &REDACTED)
            .finish()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SettingsView {
    pub label: String,
    pub base_url: String,
    pub model: String,
    pub api_key_saved: bool,
    pub sandbox_mode: String,
    pub sandbox_modes: Vec<&'static str>,
    pub auto_allow: bool,
    pub embed_base: String,
    pub embed_model: String,
    pub embed_api_key_saved: bool,
}

pub fn settings_view(settings: &AgentSettings, secrets: &Secrets) -> SettingsView {
    let main = settings.models.first().cloned().unwrap_or_default();
    SettingsView {
        api_key_saved: secrets.get(&secret_key_for(&main)).is_some(),
        label: main.label,
        base_url: main.base_url,
        model: main.model,
        sandbox_mode: view_sandbox_mode(&settings.python_mode).to_string(),
        sandbox_modes: SANDBOX_MODES.to_vec(),
        auto_allow: settings.agent_auto_allow,
        embed_base: settings.embed_base.clone(),
        embed_model: settings.embed_model.clone(),
        embed_api_key_saved: secrets.get(EMBED_SECRET_KEY).is_some(),
    }
}

pub fn validate_form(form: &SettingsForm) -> Result<(), &'static str> {
    let base_url = form.base_url.trim();
    if base_url.is_empty() {
        return Err(BASE_URL_REQUIRED_ERROR);
    }
    if !has_allowed_scheme(base_url) {
        return Err(BASE_URL_SCHEME_ERROR);
    }
    if !SANDBOX_MODES.contains(&form.sandbox_mode.trim()) {
        return Err(SANDBOX_MODE_ERROR);
    }
    validate_embeddings(form.embed_base.trim(), form.embed_model.trim())
}

pub fn apply_form(
    form: &SettingsForm,
    settings: &mut AgentSettings,
    secrets: &mut Secrets,
) -> Result<(), &'static str> {
    validate_form(form)?;
    keep_only_stored_keys(settings, secrets);
    if settings.models.is_empty() {
        settings
            .models
            .push(AgentSettings::default().models.remove(0));
    }
    apply_main_model(form, &mut settings.models[0], secrets);
    settings.python_mode = form.sandbox_mode.trim().to_string();
    settings.agent_auto_allow = form.auto_allow;
    settings.embed_base = form.embed_base.trim().to_string();
    settings.embed_model = form.embed_model.trim().to_string();
    let embed_key = form.embed_api_key.trim();
    if !embed_key.is_empty() {
        secrets.set(EMBED_SECRET_KEY.to_string(), embed_key.to_string());
    }
    Ok(())
}

pub fn form_model(form: &SettingsForm, stored: &ModelSpec) -> ModelSpec {
    let mut model = stored.clone();
    model.label = form.label.trim().to_string();
    model.base_url = form.base_url.trim().to_string();
    model.model = form.model.trim().to_string();
    let typed_key = form.api_key.trim();
    if !typed_key.is_empty() {
        model.api_key = typed_key.to_string();
    }
    model
}

fn apply_main_model(form: &SettingsForm, main: &mut ModelSpec, secrets: &mut Secrets) {
    let old_secret_key = secret_key_for(main);
    secrets.set(old_secret_key, String::new());
    *main = form_model(form, main);
}

fn keep_only_stored_keys(settings: &mut AgentSettings, secrets: &Secrets) {
    for model in &mut settings.models {
        model.api_key = secrets
            .get(&secret_key_for(model))
            .unwrap_or_default()
            .to_string();
    }
}

fn validate_embeddings(base: &str, model: &str) -> Result<(), &'static str> {
    if base.is_empty() != model.is_empty() {
        return Err(EMBED_PAIR_ERROR);
    }
    if !base.is_empty() && !has_allowed_scheme(base) {
        return Err(EMBED_URL_SCHEME_ERROR);
    }
    Ok(())
}

fn view_sandbox_mode(stored: &str) -> &str {
    let mode = stored.trim();
    if mode == LEGACY_LOCAL_MODE {
        return LEGACY_LOCAL_TARGET;
    }
    SANDBOX_MODES
        .into_iter()
        .find(|known| *known == mode)
        .unwrap_or(DEFAULT_PYTHON_MODE)
}

fn has_allowed_scheme(url: &str) -> bool {
    ALLOWED_SCHEMES.iter().any(|scheme| url.starts_with(scheme))
}
