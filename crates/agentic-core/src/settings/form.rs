use std::fmt;

use serde::{Deserialize, Serialize};

use super::agent_settings::AgentSettings;
use super::extra_keys::rekey_extra_keys;
use super::form_checks::{has_allowed_scheme, validate_embeddings, view_sandbox_mode};
use super::form_toggles::SafetyToggles;
use super::form_voice::VoiceForm;
use super::llm_options::{LlmOptionsForm, LlmOptionsView};
use super::locale_setting::{locale_codes, normalize_locale_code, saved_locale};
use super::models_form::validate_models_list;
use super::routing_form::{RoutingForm, RoutingView};
use super::secrets::{Secrets, secret_key_for};
use crate::llm::{ModelSpec, PROVIDERS, Provider};
use crate::memory::EMBED_SECRET_KEY;
use crate::ui_text::{BASE_URL_REQUIRED_ERROR, BASE_URL_SCHEME_ERROR, SANDBOX_MODE_ERROR};

pub const SANDBOX_MODES: [&str; 4] = ["auto", "seatbelt", "bwrap", "docker"];
pub const THEMES: [&str; 8] = ["system", "dark", "light", "gundam", "midnight", "nord", "sakura", "emerald"];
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
    pub locale: String,
    pub theme: String,
    #[serde(flatten)]
    pub toggles: SafetyToggles,
    #[serde(flatten)]
    pub llm: LlmOptionsForm,
    #[serde(flatten)]
    pub voice: VoiceForm,
    #[serde(flatten)]
    pub routing: RoutingForm,
}

impl fmt::Debug for SettingsForm {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SettingsForm")
            .field("label", &self.label)
            .field("base_url", &self.base_url)
            .field("model", &self.model)
            .field("api_key", &REDACTED)
            .field("sandbox_mode", &self.sandbox_mode)
            .field("auto_allow", &self.auto_allow)
            .field("embed_base", &self.embed_base)
            .field("embed_model", &self.embed_model)
            .field("embed_api_key", &REDACTED)
            .field("locale", &self.locale)
            .field("routing", &self.routing)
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
    pub locale: String,
    pub locales: Vec<&'static str>,
    pub theme: String,
    pub themes: Vec<&'static str>,
    pub providers: &'static [Provider],
    #[serde(flatten)]
    pub toggles: SafetyToggles,
    #[serde(flatten)]
    pub llm: LlmOptionsView,
    #[serde(flatten)]
    pub voice: VoiceForm,
    #[serde(flatten)]
    pub routing: RoutingView,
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
        locale: saved_locale(settings).code().to_string(),
        locales: locale_codes(),
        theme: normalize_theme(&settings.agent_theme).to_string(),
        themes: THEMES.to_vec(),
        providers: PROVIDERS,
        toggles: SafetyToggles::from_settings(settings),
        llm: LlmOptionsView::from_settings(settings),
        voice: VoiceForm::from_settings(settings),
        routing: RoutingView::from_settings(settings, secrets),
    }
}

pub fn validate_form(form: &SettingsForm) -> Result<(), &'static str> {
    if let Some(entries) = form.routing.active_models() {
        validate_models_list(entries)?;
    } else {
        let base_url = form.base_url.trim();
        if base_url.is_empty() {
            return Err(BASE_URL_REQUIRED_ERROR);
        }
        if !has_allowed_scheme(base_url) {
            return Err(BASE_URL_SCHEME_ERROR);
        }
    }
    if !SANDBOX_MODES.contains(&form.sandbox_mode.trim()) {
        return Err(SANDBOX_MODE_ERROR);
    }
    validate_embeddings(form.embed_base.trim(), form.embed_model.trim())?;
    form.voice.validate()
}

pub fn apply_form(
    form: &SettingsForm,
    settings: &mut AgentSettings,
    secrets: &mut Secrets,
) -> Result<(), &'static str> {
    validate_form(form)?;
    keep_only_stored_keys(settings, secrets);
    if !form.routing.apply_models(&form.base_url, &form.api_key, settings, secrets) {
        if settings.models.is_empty() {
            settings.models.push(AgentSettings::default().models.remove(0));
        }
        let prev = settings.models[0].display_label().to_string();
        apply_main_model(form, &mut settings.models[0], secrets);
        let curr = settings.models[0].display_label().to_string();
        rekey_extra_keys(settings, &prev, &curr);
    }
    form.routing.apply_options(settings);
    settings.python_mode = form.sandbox_mode.trim().to_string();
    settings.agent_auto_allow = form.auto_allow;
    if let Some(code) = normalize_locale_code(&form.locale) {
        settings.agent_locale = code.to_string();
    }
    if !form.theme.trim().is_empty() {
        settings.agent_theme = normalize_theme(&form.theme).to_string();
    }
    form.toggles.apply(settings);
    form.llm.apply(settings);
    form.voice.apply(settings);
    settings.embed_base = form.embed_base.trim().to_string();
    settings.embed_model = form.embed_model.trim().to_string();
    if !form.embed_api_key.trim().is_empty() {
        secrets.set(EMBED_SECRET_KEY.to_string(), form.embed_api_key.trim().to_string());
    }
    Ok(())
}

pub fn normalize_theme(raw: &str) -> &'static str {
    let trimmed = raw.trim().to_ascii_lowercase();
    THEMES.into_iter().find(|k| *k == trimmed).unwrap_or("system")
}

pub fn form_model(form: &SettingsForm, stored: &ModelSpec) -> ModelSpec {
    let mut model = stored.clone();
    model.label = form.label.trim().to_string();
    model.base_url = form.base_url.trim().to_string();
    model.model = form.model.trim().to_string();
    if !form.api_key.trim().is_empty() {
        model.api_key = form.api_key.trim().to_string();
    }
    model
}

fn apply_main_model(form: &SettingsForm, main: &mut ModelSpec, secrets: &mut Secrets) {
    secrets.set(secret_key_for(main), String::new());
    *main = form_model(form, main);
}

fn keep_only_stored_keys(settings: &mut AgentSettings, secrets: &Secrets) {
    for model in &mut settings.models {
        model.api_key = secrets.get(&secret_key_for(model)).unwrap_or_default().to_string();
    }
}
