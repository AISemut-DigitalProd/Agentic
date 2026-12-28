use agentic_core::settings::{AgentSettings, LlmOptionsForm, load_settings, save_settings};
use serde_json::{Value, json};
use tauri::{AppHandle, Manager};

use super::AgentHost;
use super::panel_ui::emit;
use crate::state::AppState;

const SAVING_EVENT: &str = "llmSaving";
const SAVE_FAILED_PREFIX: &str = "Gagal menyimpan: ";
const INVALID_PAYLOAD_MESSAGE: &str = "Isi permintaan tidak dapat dibaca.";

pub fn handle(app: &AppHandle, op: &str, payload: &Value) -> bool {
    match op {
        "llmSavingStatus" => emit_status(app, None),
        "llmSavingSave" => save(app, payload),
        _ => return false,
    }
    true
}

fn emit_status(app: &AppHandle, error: Option<&str>) {
    let settings = load_settings(&app.state::<AppState>().paths);
    let report = app.state::<AgentHost>().llm_services().tracker().report();
    let labels: Vec<&str> = settings.models.iter().map(|m| m.display_label()).collect();
    emit(
        app,
        SAVING_EVENT,
        json!({
            "ok": error.is_none(),
            "error": error,
            "enabled": settings.agent_saving_mode,
            "localModel": settings.agent_saving_local_model,
            "cheapModel": settings.agent_saving_cheap_model,
            "models": labels,
            "report": report,
        }),
    );
}

fn save(app: &AppHandle, payload: &Value) {
    let Ok(form) = serde_json::from_value::<LlmOptionsForm>(payload.clone()) else {
        return emit_status(app, Some(INVALID_PAYLOAD_MESSAGE));
    };
    let paths = &app.state::<AppState>().paths;
    let mut settings = load_settings(paths);
    form.apply(&mut settings);
    if let Err(error) = save_settings(paths, &settings) {
        return emit_status(app, Some(&format!("{SAVE_FAILED_PREFIX}{error}")));
    }
    apply_live(app, &settings);
    emit_status(app, None);
}

fn apply_live(app: &AppHandle, settings: &AgentSettings) {
    let host = app.state::<AgentHost>();
    let policy = host.llm_services().policy_for(settings, &settings.models);
    if let Some(runtime) = host.runtime().as_ref() {
        runtime.llm().bridge().set_saving_policy(policy);
    }
}
