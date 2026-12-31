use super::agent_settings::AgentSettings;
use super::extra_keys::{rekey_extra_keys, replace_extra_keys};
use super::form_checks::has_allowed_scheme;
use super::model_entry::ModelEntryForm;
use super::probe_model::probe_model;
use super::secrets::{Secrets, secret_key_for};
use crate::llm::ModelSpec;
use crate::ui_text::{
    BASE_URL_REQUIRED_ERROR, BASE_URL_SCHEME_ERROR, MODEL_ENTRY_MISSING_ERROR,
    MODEL_LABEL_TAKEN_ERROR, MODEL_NAME_REQUIRED_ERROR,
};

pub fn validate_entry(entry: &ModelEntryForm) -> Result<(), &'static str> {
    let base_url = entry.base_url.trim();
    if base_url.is_empty() {
        return Err(BASE_URL_REQUIRED_ERROR);
    }
    if !has_allowed_scheme(base_url) {
        return Err(BASE_URL_SCHEME_ERROR);
    }
    if entry.model.trim().is_empty() {
        return Err(MODEL_NAME_REQUIRED_ERROR);
    }
    Ok(())
}

pub fn stored_entry(settings: &AgentSettings, secrets: &Secrets, label: &str) -> ModelSpec {
    let Some(stored) = settings.models.iter().find(|m| m.matches_label(label)) else {
        return ModelSpec::default();
    };
    let mut stored = stored.clone();
    stored.api_key = secrets
        .get(&secret_key_for(&stored))
        .unwrap_or_default()
        .to_string();
    stored
}

pub fn entry_probe(
    entry: &ModelEntryForm,
    settings: &AgentSettings,
    secrets: &Secrets,
) -> ModelSpec {
    probe_model(entry, &stored_entry(settings, secrets, &entry.original))
}

pub fn save_entry(
    entry: &ModelEntryForm,
    settings: &mut AgentSettings,
    secrets: &mut Secrets,
) -> Result<(), &'static str> {
    validate_entry(entry)?;
    settings.models.retain(ModelSpec::is_configured);
    let index = position(settings, &entry.original);
    let label = entry.display_label();
    let taken = settings
        .models
        .iter()
        .enumerate()
        .any(|(at, model)| Some(at) != index && model.display_label() == label);
    if taken {
        return Err(MODEL_LABEL_TAKEN_ERROR);
    }
    let spec = entry_probe(entry, settings, secrets);
    match index {
        Some(at) => replace_at(settings, secrets, at, spec),
        None => {
            secrets.set(secret_key_for(&spec), spec.api_key.clone());
            settings.models.push(spec);
        }
    }
    Ok(())
}

fn replace_at(settings: &mut AgentSettings, secrets: &mut Secrets, at: usize, spec: ModelSpec) {
    let previous = settings.models[at].display_label().to_string();
    secrets.set(secret_key_for(&settings.models[at]), String::new());
    rekey_extra_keys(settings, &previous, spec.display_label());
    secrets.set(secret_key_for(&spec), spec.api_key.clone());
    settings.models[at] = spec;
}

pub fn remove_entry(
    label: &str,
    settings: &mut AgentSettings,
    secrets: &mut Secrets,
) -> Result<(), &'static str> {
    let at = position(settings, label).ok_or(MODEL_ENTRY_MISSING_ERROR)?;
    let removed = settings.models.remove(at);
    secrets.set(secret_key_for(&removed), String::new());
    replace_extra_keys(settings, secrets, removed.display_label(), &[]);
    if settings.models.is_empty() {
        settings.models = AgentSettings::default().models;
    }
    Ok(())
}

pub fn promote_entry(label: &str, settings: &mut AgentSettings) -> Result<(), &'static str> {
    let at = position(settings, label).ok_or(MODEL_ENTRY_MISSING_ERROR)?;
    let promoted = settings.models.remove(at);
    settings.models.insert(0, promoted);
    Ok(())
}

fn position(settings: &AgentSettings, label: &str) -> Option<usize> {
    settings.models.iter().position(|m| m.matches_label(label))
}
