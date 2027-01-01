use agentic_core::llm::{
    CONNECTION_TEST_TIMEOUT, connection_failure_hint, fetch_provider_models, test_connection,
};
use agentic_core::settings::{
    AgentSettings, SettingsForm, apply_form, apply_saved_locale, form_model, load_secrets,
    load_settings, normalize_base, normalize_locale_code, normalize_theme, save_secrets,
    save_settings, secrets_in_plaintext, settings_view, validate_form,
};
use agentic_core::ui_text::{
    SETTINGS_BUSY_MESSAGE, SETTINGS_CONNECTED_MESSAGE, SETTINGS_INVALID_FORM_MESSAGE,
    SETTINGS_RELOAD_FAILED_MESSAGE, SETTINGS_RELOADED_MESSAGE, SETTINGS_SAVE_FAILED_MESSAGE,
    SETTINGS_SAVED_RELOADING_MESSAGE, SETTINGS_TEST_FAILED_MESSAGE, SETTINGS_TEST_HINTED_MESSAGE,
    SETTINGS_TESTING_MESSAGE, localize, render as render_text,
};
use serde_json::{Value, json};
use tauri::{AppHandle, Emitter, Manager};

use super::AgentHost;
use super::panel_ui::emit;
use super::setup::spawn_setup;
use crate::state::AppState;
use crate::window::TAB_STRIP_LABEL;

const RENDER_EVENT: &str = "settingsRender";
const STATUS_EVENT: &str = "settingsStatus";
const MODELS_LOADED_EVENT: &str = "settingsModelsLoaded";
const THEME_EVENT: &str = "themeChanged";
const LOCALE_EVENT: &str = "localeChanged";
const FORM_FIELD: &str = "form";
const PLAINTEXT_FIELD: &str = "plaintextSecrets";

pub fn handle(app: &AppHandle, op: &str, payload: &Value) -> bool {
    match op {
        "settingsPage" => render(app, ""),
        "settingsSave" => save(app, payload),
        "settingsTest" => test(app, payload),
        "settingsFetchModels" => fetch_models(app, payload),
        "themeSet" => set_theme(app, payload),
        "localeSet" => set_locale(app, payload),
        _ => return false,
    }
    true
}

fn emit_theme(app: &AppHandle, theme: &str) {
    let normalized = normalize_theme(theme);
    emit(app, THEME_EVENT, json!({ "theme": normalized }));
    let _ = app.emit_to(TAB_STRIP_LABEL, THEME_EVENT, json!({ "theme": normalized }));
}

fn emit_locale(app: &AppHandle, locale: &str) {
    let normalized = normalize_locale_code(locale).unwrap_or("en");
    emit(app, LOCALE_EVENT, json!({ "locale": normalized }));
    let _ = app.emit_to(TAB_STRIP_LABEL, LOCALE_EVENT, json!({ "locale": normalized }));
}

fn set_locale(app: &AppHandle, payload: &Value) {
    let raw = payload["locale"].as_str().unwrap_or("en");
    let Some(code) = normalize_locale_code(raw) else {
        return;
    };
    let paths = &app.state::<AppState>().paths;
    let mut settings = load_settings(paths);
    settings.agent_locale = code.to_string();
    if save_settings(paths, &settings).is_ok() {
        apply_saved_locale(&settings);
        emit_locale(app, code);
    }
}

fn set_theme(app: &AppHandle, payload: &Value) {
    let raw = payload["theme"].as_str().unwrap_or("system");
    let theme = normalize_theme(raw).to_string();
    let paths = &app.state::<AppState>().paths;
    let mut settings = load_settings(paths);
    settings.agent_theme = theme.clone();
    if save_settings(paths, &settings).is_ok() {
        emit_theme(app, &theme);
    }
}

fn render(app: &AppHandle, status: &str) {
    let paths = &app.state::<AppState>().paths;
    let view = settings_view(&load_settings(paths), &load_secrets(paths));
    emit(
        app,
        RENDER_EVENT,
        json!({
            "settings": view,
            "status": status,
            PLAINTEXT_FIELD: secrets_in_plaintext(paths),
        }),
    );
}

fn emit_status(app: &AppHandle, ok: bool, text: &str) {
    emit(app, STATUS_EVENT, json!({ "ok": ok, "text": text }));
}

fn parse_form(payload: &Value) -> Option<SettingsForm> {
    serde_json::from_value(payload[FORM_FIELD].clone()).ok()
}

pub(super) fn agent_running(app: &AppHandle) -> bool {
    app.state::<AgentHost>()
        .runtime()
        .as_ref()
        .is_some_and(|runtime| runtime.state.running)
}

fn save(app: &AppHandle, payload: &Value) {
    if agent_running(app) {
        return emit_status(app, false, localize(SETTINGS_BUSY_MESSAGE));
    }
    let Some(form) = parse_form(payload) else {
        return emit_status(app, false, localize(SETTINGS_INVALID_FORM_MESSAGE));
    };
    if let Err(error) = store_form(app, &form) {
        return emit_status(
            app,
            false,
            &render_text(SETTINGS_SAVE_FAILED_MESSAGE, &[("error", &error)]),
        );
    }
    render(app, localize(SETTINGS_SAVED_RELOADING_MESSAGE));
    reload_models(app);
}

fn store_form(app: &AppHandle, form: &SettingsForm) -> Result<(), String> {
    let paths = &app.state::<AppState>().paths;
    let mut settings = load_settings(paths);
    let mut secrets = load_secrets(paths);
    apply_form(form, &mut settings, &mut secrets).map_err(|error| localize(error).to_string())?;
    save_secrets(paths, &secrets).map_err(|error| error.to_string())?;
    save_settings(paths, &settings).map_err(|error| error.to_string())?;
    let locale = apply_saved_locale(&settings);
    emit_locale(app, locale.code());
    emit_theme(app, &settings.agent_theme);
    Ok(())
}

fn reload_models(app: &AppHandle) {
    let setup = spawn_setup(app.clone());
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        let failure = match setup.await {
            Ok(Ok(())) => return emit_status(&app, true, localize(SETTINGS_RELOADED_MESSAGE)),
            Ok(Err(error)) => error,
            Err(error) => error.to_string(),
        };
        let message = render_text(SETTINGS_RELOAD_FAILED_MESSAGE, &[("error", &failure)]);
        emit_status(&app, false, &message);
    });
}

fn test(app: &AppHandle, payload: &Value) {
    let Some(form) = parse_form(payload) else {
        return emit_status(app, false, localize(SETTINGS_INVALID_FORM_MESSAGE));
    };
    if let Err(error) = validate_form(&form) {
        return emit_status(app, false, localize(error));
    }
    let settings = load_settings(&app.state::<AppState>().paths);
    let mut stored = settings.models.first().cloned().unwrap_or_default();
    if stored.api_key.is_empty() {
        stored.api_key = saved_key_for_url(&settings, &form.base_url);
    }
    let mut model = form_model(&form, &stored);
    if model.base_url.is_empty()
        && let Some(first) = form.routing.active_models().and_then(|list| list.first())
    {
        model.base_url = first.base_url.clone();
        model.model = first.model.clone();
        if model.api_key.is_empty() {
            model.api_key = saved_key_for_url(&settings, &first.base_url);
        }
    }
    emit_status(app, true, localize(SETTINGS_TESTING_MESSAGE));
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        match test_connection(model, CONNECTION_TEST_TIMEOUT).await {
            Ok(name) => emit_status(&app, true, &render_text(SETTINGS_CONNECTED_MESSAGE, &[("name", &name)])),
            Err(error) => emit_status(&app, false, &failure_text(&error)),
        }
    });
}

fn fetch_models(app: &AppHandle, payload: &Value) {
    let base_url = payload["baseUrl"].as_str().unwrap_or("").trim().to_string();
    let typed_key = payload["apiKey"].as_str().unwrap_or("").trim().to_string();
    let settings = load_settings(&app.state::<AppState>().paths);
    let api_key = if typed_key.is_empty() { saved_key_for_url(&settings, &base_url) } else { typed_key };
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        let body = match fetch_provider_models(&base_url, &api_key).await {
            Ok(models) => json!({ "ok": true, "baseUrl": base_url, "models": models }),
            Err(error) => json!({ "ok": false, "baseUrl": base_url, "error": error }),
        };
        emit(&app, MODELS_LOADED_EVENT, body);
    });
}

fn saved_key_for_url(settings: &AgentSettings, base_url: &str) -> String {
    let wanted = normalize_base(base_url);
    settings
        .models
        .iter()
        .find(|m| !m.api_key.is_empty() && normalize_base(&m.base_url) == wanted)
        .map(|m| m.api_key.clone())
        .unwrap_or_default()
}

fn failure_text(error: &str) -> String {
    match connection_failure_hint(error) {
        Some(hint) => render_text(SETTINGS_TEST_HINTED_MESSAGE, &[("hint", localize(hint)), ("error", error)]),
        None => render_text(SETTINGS_TEST_FAILED_MESSAGE, &[("error", error)]),
    }
}
