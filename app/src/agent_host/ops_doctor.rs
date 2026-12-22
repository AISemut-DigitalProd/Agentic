use agentic_core::doctor::{CheckResult, CheckStatus, DoctorReport};
use agentic_linux::doctor::run_local_doctor;
use serde_json::{Value, json};
use tauri::AppHandle;

use super::panel_ui::emit;

const DOCTOR_OP: &str = "doctorRun";
const DOCTOR_EVENT: &str = "doctorReport";
const BROWSER_CONNECTED_KEY: &str = "browserConnected";

pub fn handle(app: &AppHandle, op: &str, payload: &Value) -> bool {
    if op != DOCTOR_OP {
        return false;
    }
    let browser_connected = payload[BROWSER_CONNECTED_KEY].as_bool().unwrap_or(false);
    let report = tauri::async_runtime::spawn_blocking(move || {
        run_local_doctor(Vec::new(), browser_connected)
    });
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
