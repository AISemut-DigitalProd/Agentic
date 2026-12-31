use std::collections::BTreeMap;
use std::time::Instant;

use agentic_core::llm::{KeyPoolSet, KeyStatus, KeyView, ModelSpec};
use agentic_core::settings::{
    AgentSettings, Secrets, add_extra_keys, load_secrets, load_settings, remove_extra_key,
    replace_extra_keys, save_secrets, save_settings,
};
use serde_json::{Value, json};
use tauri::{AppHandle, Manager};

use super::ops_pages_settings::agent_running;
use super::panel_ui::emit;
use super::primary_key::primary_key_status;
use super::setup::spawn_setup;
use super::{AgentHost, ops_llm_catalog, ops_llm_saving, ops_models};
use crate::state::AppState;

const KEYS_EVENT: &str = "llmKeys";
const BUSY_MESSAGE: &str = "Agen sedang berjalan. Hentikan dulu sebelum mengubah kunci API.";
const UNKNOWN_MODEL_MESSAGE: &str = "Model tidak ditemukan.";
const UNKNOWN_KEY_MESSAGE: &str = "Kunci tidak ditemukan.";
const SAVE_FAILED_PREFIX: &str = "Gagal menyimpan: ";
const RELOAD_FAILED_PREFIX: &str = "Tersimpan, tetapi model gagal dimuat: ";

pub fn handle(app: &AppHandle, op: &str, payload: &Value) -> bool {
    match op {
        "llmKeysList" => emit_keys(app, None),
        "llmKeysSave" => save_keys(app, payload),
        "llmKeysRemove" => remove_key(app, payload),
        _ => {
            return ops_llm_saving::handle(app, op, payload)
                || ops_llm_catalog::handle(app, op, payload)
                || ops_models::handle(app, op, payload);
        }
    }
    true
}

fn emit_keys(app: &AppHandle, error: Option<&str>) {
    let paths = &app.state::<AppState>().paths;
    let settings = load_settings(paths);
    let views = key_views(app, &settings, &load_secrets(paths));
    let models: Vec<Value> = settings
        .models
        .iter()
        .map(|model| model_entry(model, &views))
        .collect();
    emit(
        app,
        KEYS_EVENT,
        json!({ "ok": error.is_none(), "error": error, "models": models }),
    );
}

fn model_entry(model: &ModelSpec, views: &BTreeMap<String, Vec<KeyView>>) -> Value {
    let label = model.display_label();
    let pooled = views.get(label);
    let keys = pooled.cloned().unwrap_or_else(|| {
        primary_key_status(model)
            .map(|status| vec![KeyView::from(&status)])
            .unwrap_or_default()
    });
    json!({ "label": label, "hasPool": pooled.is_some(), "keys": keys })
}

fn key_views(
    app: &AppHandle,
    settings: &AgentSettings,
    secrets: &Secrets,
) -> BTreeMap<String, Vec<KeyView>> {
    key_statuses(app, settings, secrets)
        .into_iter()
        .map(|(label, statuses)| (label, statuses.iter().map(KeyView::from).collect()))
        .collect()
}

pub fn key_statuses(
    app: &AppHandle,
    settings: &AgentSettings,
    secrets: &Secrets,
) -> BTreeMap<String, Vec<KeyStatus>> {
    let host = app.state::<AgentHost>();
    if let Some(runtime) = host.runtime().as_ref() {
        return runtime
            .llm()
            .bridge()
            .client()
            .key_pools()
            .quota_view(Instant::now());
    }
    KeyPoolSet::for_models(&settings.agent_key_pool, secrets, &settings.models)
        .quota_view(Instant::now())
}

fn text_list(value: &Value) -> Vec<String> {
    value
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|item| item.as_str().map(str::to_string))
        .collect()
}

fn save_keys(app: &AppHandle, payload: &Value) {
    let keys = text_list(&payload["keys"]);
    let replace = payload["replace"].as_bool().unwrap_or(false);
    change_keys(app, payload, |settings, secrets, label| {
        if replace {
            replace_extra_keys(settings, secrets, label, &keys);
        } else {
            add_extra_keys(settings, secrets, label, &keys);
        }
        true
    });
}

fn remove_key(app: &AppHandle, payload: &Value) {
    let reference = payload["reference"]
        .as_str()
        .unwrap_or_default()
        .to_string();
    change_keys(app, payload, |settings, secrets, label| {
        remove_extra_key(settings, secrets, label, &reference)
    });
}

fn change_keys(
    app: &AppHandle,
    payload: &Value,
    change: impl FnOnce(&mut AgentSettings, &mut Secrets, &str) -> bool,
) {
    if agent_running(app) {
        return emit_keys(app, Some(BUSY_MESSAGE));
    }
    let label = payload["label"].as_str().unwrap_or_default().trim();
    let paths = &app.state::<AppState>().paths;
    let mut settings = load_settings(paths);
    let mut secrets = load_secrets(paths);
    if !settings.models.iter().any(|m| m.display_label() == label) {
        return emit_keys(app, Some(UNKNOWN_MODEL_MESSAGE));
    }
    if !change(&mut settings, &mut secrets, label) {
        return emit_keys(app, Some(UNKNOWN_KEY_MESSAGE));
    }
    let stored = save_secrets(paths, &secrets).and_then(|()| save_settings(paths, &settings));
    if let Err(error) = stored {
        return emit_keys(app, Some(&format!("{SAVE_FAILED_PREFIX}{error}")));
    }
    reload_then_emit(app);
}

fn reload_then_emit(app: &AppHandle) {
    let setup = spawn_setup(app.clone());
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        let failure = match setup.await {
            Ok(Ok(())) => None,
            Ok(Err(error)) => Some(error),
            Err(error) => Some(error.to_string()),
        };
        let message = failure.map(|error| format!("{RELOAD_FAILED_PREFIX}{error}"));
        emit_keys(&app, message.as_deref());
    });
}
