mod probe;

use agentic_core::llm::PROVIDERS;
use agentic_core::settings::{
    AgentSettings, ModelEntryForm, Secrets, load_secrets, load_settings, promote_entry,
    remove_entry, roster_rows, save_entry, save_secrets, save_settings,
};
use agentic_core::ui_text::{
    SETTINGS_BUSY_MESSAGE, SETTINGS_INVALID_FORM_MESSAGE, SETTINGS_RELOAD_FAILED_MESSAGE,
    SETTINGS_RELOADED_MESSAGE, SETTINGS_SAVE_FAILED_MESSAGE, localize, render as render_text,
};
use serde_json::{Value, json};
use tauri::{AppHandle, Manager};

use super::ops_pages_settings::agent_running;
use super::panel_ui::emit;
use super::setup::spawn_setup;
use crate::state::AppState;

const ROSTER_EVENT: &str = "modelRoster";
const ENTRY_FIELD: &str = "entry";
const LABEL_FIELD: &str = "label";

pub fn handle(app: &AppHandle, op: &str, payload: &Value) -> bool {
    match op {
        "modelRoster" => emit_roster(app, true, ""),
        "modelSave" => save(app, payload),
        "modelRemove" => change(app, |settings, secrets| {
            remove_entry(label_of(payload), settings, secrets)
        }),
        "modelPromote" => change(app, |settings, _| {
            promote_entry(label_of(payload), settings)
        }),
        _ => return probe::handle(app, op, payload),
    }
    true
}

pub(super) fn parse_entry(payload: &Value) -> Option<ModelEntryForm> {
    serde_json::from_value(payload[ENTRY_FIELD].clone()).ok()
}

fn label_of(payload: &Value) -> &str {
    payload[LABEL_FIELD].as_str().unwrap_or_default()
}

fn emit_roster(app: &AppHandle, ok: bool, status: &str) {
    let paths = &app.state::<AppState>().paths;
    let rows = roster_rows(&load_settings(paths), &load_secrets(paths));
    emit(
        app,
        ROSTER_EVENT,
        json!({ "ok": ok, "status": status, "models": rows, "providers": PROVIDERS }),
    );
}

fn save(app: &AppHandle, payload: &Value) {
    let Some(entry) = parse_entry(payload) else {
        return emit_roster(app, false, localize(SETTINGS_INVALID_FORM_MESSAGE));
    };
    change(app, |settings, secrets| {
        save_entry(&entry, settings, secrets)
    });
}

fn change(
    app: &AppHandle,
    apply: impl FnOnce(&mut AgentSettings, &mut Secrets) -> Result<(), &'static str>,
) {
    if agent_running(app) {
        return emit_roster(app, false, localize(SETTINGS_BUSY_MESSAGE));
    }
    let paths = &app.state::<AppState>().paths;
    let mut settings = load_settings(paths);
    let mut secrets = load_secrets(paths);
    if let Err(error) = apply(&mut settings, &mut secrets) {
        return emit_roster(app, false, localize(error));
    }
    let stored = save_secrets(paths, &secrets).and_then(|()| save_settings(paths, &settings));
    if let Err(error) = stored {
        let message = render_text(
            SETTINGS_SAVE_FAILED_MESSAGE,
            &[("error", &error.to_string())],
        );
        return emit_roster(app, false, &message);
    }
    reload_then_emit(app);
}

fn reload_then_emit(app: &AppHandle) {
    let setup = spawn_setup(app.clone());
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        let failure = match setup.await {
            Ok(Ok(())) => return emit_roster(&app, true, localize(SETTINGS_RELOADED_MESSAGE)),
            Ok(Err(error)) => error,
            Err(error) => error.to_string(),
        };
        let message = render_text(SETTINGS_RELOAD_FAILED_MESSAGE, &[("error", &failure)]);
        emit_roster(&app, false, &message);
    });
}
