use serde_json::{Value, json};
use tauri::{AppHandle, Manager};

use super::panel_ui::{emit, emit_log};
use crate::state::AppState;

const LIST_OP: &str = "egressList";
const SET_OP: &str = "egressSet";
const REVOKE_OP: &str = "egressRevoke";
const POLICY_EVENT: &str = "egressPolicy";
const FAILURE_LOG_PREFIX: &str = "egress policy: ";

pub fn handle(app: &AppHandle, op: &str, payload: &Value) -> bool {
    match op {
        LIST_OP => {}
        SET_OP => set_hosts(app, payload),
        REVOKE_OP => revoke(app, payload),
        _ => return false,
    }
    emit_rules(app);
    true
}

fn set_hosts(app: &AppHandle, payload: &Value) {
    let Some(secret) = secret_name(payload) else {
        return;
    };
    let hosts: Vec<String> = payload["hosts"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|host| host.as_str().map(str::to_string))
        .collect();
    let outcome = app.state::<AppState>().egress.set_hosts(&secret, &hosts);
    report_failure(app, outcome.err());
}

fn revoke(app: &AppHandle, payload: &Value) {
    let Some(secret) = secret_name(payload) else {
        return;
    };
    let outcome = app.state::<AppState>().egress.revoke(&secret);
    report_failure(app, outcome.err());
}

fn secret_name(payload: &Value) -> Option<String> {
    let name = payload["secret"].as_str()?.trim();
    (!name.is_empty()).then(|| name.to_string())
}

fn report_failure(app: &AppHandle, error: Option<std::io::Error>) {
    if let Some(error) = error {
        emit_log(app, &format!("{FAILURE_LOG_PREFIX}{error}"));
    }
}

fn emit_rules(app: &AppHandle) {
    let rules = app.state::<AppState>().egress.rules();
    emit(app, POLICY_EVENT, json!({ "rules": rules }));
}
