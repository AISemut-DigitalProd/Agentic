use agentic_core::settings::{
    SettingsForm, apply_form, apply_saved_locale, load_secrets, load_settings, save_secrets,
    save_settings, secrets_in_plaintext, settings_view,
};
use agentic_core::ui_text::{
    SETTINGS_BUSY_MESSAGE, SETTINGS_INVALID_FORM_MESSAGE, SETTINGS_RELOAD_FAILED_MESSAGE,
    SETTINGS_RELOADED_MESSAGE, SETTINGS_SAVE_FAILED_MESSAGE, SETTINGS_SAVED_RELOADING_MESSAGE,
    localize, render as render_text,
};
use serde_json::{Value, json};
use tauri::{AppHandle, Manager};

use super::AgentHost;
use super::panel_ui::emit;
use super::setup::spawn_setup;
use crate::state::AppState;

const RENDER_EVENT: &str = "settingsRender";
const STATUS_EVENT: &str = "settingsStatus";
const FORM_FIELD: &str = "form";
const PLAINTEXT_FIELD: &str = "plaintextSecrets";

pub fn handle(app: &AppHandle, op: &str, payload: &Value) -> bool {
    match op {
        "settingsPage" => render(app, ""),
        "settingsSave" => save(app, payload),
        _ => return false,
    }
    true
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
    apply_form(form, &mut settings, &mut secrets)?;
    save_secrets(paths, &secrets).map_err(|error| error.to_string())?;
    save_settings(paths, &settings).map_err(|error| error.to_string())?;
    apply_saved_locale(&settings);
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
