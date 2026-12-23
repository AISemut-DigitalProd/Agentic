use agentic_core::llm::{CONNECTION_TEST_TIMEOUT, test_connection};
use agentic_core::settings::{
    SettingsForm, apply_form, apply_saved_locale, form_model, load_secrets, load_settings,
    save_secrets, save_settings, settings_view, validate_form,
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
const BUSY_MESSAGE: &str = "Agen sedang berjalan. Hentikan dulu sebelum menyimpan pengaturan.";
const INVALID_FORM_MESSAGE: &str = "Isi formulir tidak dapat dibaca.";
const SAVED_RELOADING_MESSAGE: &str = "Tersimpan. Memuat ulang model…";
const RELOADED_MESSAGE: &str = "Tersimpan. Model baru siap dipakai.";
const RELOAD_FAILED_PREFIX: &str = "Tersimpan, tetapi model gagal dimuat: ";
const SAVE_FAILED_PREFIX: &str = "Gagal menyimpan: ";
const TESTING_MESSAGE: &str = "Menguji koneksi…";
const CONNECTED_PREFIX: &str = "Terhubung ke ";
const TEST_FAILED_PREFIX: &str = "Gagal: ";

pub fn handle(app: &AppHandle, op: &str, payload: &Value) -> bool {
    match op {
        "settingsPage" => render(app, ""),
        "settingsSave" => save(app, payload),
        "settingsTest" => test(app, payload),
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
        json!({ "settings": view, "status": status }),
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
        return emit_status(app, false, BUSY_MESSAGE);
    }
    let Some(form) = parse_form(payload) else {
        return emit_status(app, false, INVALID_FORM_MESSAGE);
    };
    if let Err(error) = store_form(app, &form) {
        return emit_status(app, false, &format!("{SAVE_FAILED_PREFIX}{error}"));
    }
    render(app, SAVED_RELOADING_MESSAGE);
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
        match setup.await {
            Ok(Ok(())) => emit_status(&app, true, RELOADED_MESSAGE),
            Ok(Err(error)) => emit_status(&app, false, &format!("{RELOAD_FAILED_PREFIX}{error}")),
            Err(error) => emit_status(&app, false, &format!("{RELOAD_FAILED_PREFIX}{error}")),
        }
    });
}

fn test(app: &AppHandle, payload: &Value) {
    let Some(form) = parse_form(payload) else {
        return emit_status(app, false, INVALID_FORM_MESSAGE);
    };
    if let Err(error) = validate_form(&form) {
        return emit_status(app, false, error);
    }
    let settings = load_settings(&app.state::<AppState>().paths);
    let stored = settings.models.into_iter().next().unwrap_or_default();
    let model = form_model(&form, &stored);
    emit_status(app, true, TESTING_MESSAGE);
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        match test_connection(model, CONNECTION_TEST_TIMEOUT).await {
            Ok(name) => emit_status(&app, true, &format!("{CONNECTED_PREFIX}{name}")),
            Err(error) => emit_status(&app, false, &format!("{TEST_FAILED_PREFIX}{error}")),
        }
    });
}
