use agentic_core::doctor::{CheckResult, CheckStatus, DoctorReport};
use agentic_core::llm::{KeyState, KeyStatus, PRIMARY_KEY_REFERENCE, mask_key};
use agentic_core::settings::AgentSettings;
use agentic_core::settings::{load_secrets, load_settings};
use agentic_linux::doctor::run_local_doctor;
use serde_json::{Value, json};
use tauri::{AppHandle, Manager};

use super::ops_llm::key_statuses;
use super::panel_ui::emit;
use crate::state::AppState;

const DOCTOR_OP: &str = "doctorRun";
const DOCTOR_EVENT: &str = "doctorReport";
const BROWSER_CONNECTED_KEY: &str = "browserConnected";

pub fn handle(app: &AppHandle, op: &str, payload: &Value) -> bool {
    if op != DOCTOR_OP {
        return false;
    }
    let browser_connected = payload[BROWSER_CONNECTED_KEY].as_bool().unwrap_or(false);
    let keys = configured_keys(app);
    let report =
        tauri::async_runtime::spawn_blocking(move || run_local_doctor(keys, browser_connected));
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        let body = match report.await {
            Ok(report) => report_json(&report),
            Err(error) => json!({"ok": false, "error": error.to_string()}),
        };
        emit(&app, DOCTOR_EVENT, body);
    });
    true
}

fn configured_keys(app: &AppHandle) -> Vec<KeyStatus> {
    let paths = &app.state::<AppState>().paths;
    let settings = load_settings(paths);
    let pooled = key_statuses(app, &settings, &load_secrets(paths));
    let mut keys = primary_keys_without_pool(&settings, |label| pooled.contains_key(label));
    keys.extend(pooled.into_values().flatten());
    keys
}

fn primary_keys_without_pool(
    settings: &AgentSettings,
    has_pool: impl Fn(&str) -> bool,
) -> Vec<KeyStatus> {
    settings
        .models
        .iter()
        .filter(|model| !model.api_key.is_empty() && !has_pool(model.display_label()))
        .map(|model| KeyStatus {
            reference: format!("{PRIMARY_KEY_REFERENCE}:{}", model.display_label()),
            masked: mask_key(&model.api_key),
            state: KeyState::Ready,
            retry_in: None,
            quota: None,
            uses: 0,
        })
        .collect()
}

fn report_json(report: &DoctorReport) -> Value {
    json!({
        "ok": true,
        "healthy": report.is_healthy(),
        "checks": report.checks.iter().map(check_json).collect::<Vec<_>>(),
    })
}

fn check_json(check: &CheckResult) -> Value {
    json!({
        "id": check.id,
        "label": check.label,
        "passed": check.status == CheckStatus::Passed,
        "detail": check.detail,
        "fix": check.fix.as_ref().map(|fix| fix.description.clone()),
    })
}
