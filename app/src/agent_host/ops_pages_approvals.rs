use agentic_core::approval::{ApprovalStore, AuditLog};
use serde_json::{Value, json};
use tauri::{AppHandle, Manager};

use super::panel_ui::emit;
use crate::state::AppState;

const APPROVALS_EVENT: &str = "apprRender";
const AUDIT_LIMIT: usize = 40;
const RULE_REMOVED: &str = "Agent will ask every time for this permission.";
const RULES_RESET: &str = "All saved permissions were reset.";
const RESET_FAILED: &str = "Could not reset saved permissions. Try again.";
const REMOVE_FAILED: &str = "Could not remove this permission. Try again.";
const NO_STATUS: &str = "";

pub fn handle(app: &AppHandle, op: &str, payload: &Value) -> bool {
    let paths = &app.state::<AppState>().paths;
    let store = ApprovalStore::at(paths.approvals_file());
    let status = match op {
        "apprPage" => NO_STATUS,
        "apprRemove" => remove_rule(&store, payload),
        "apprForgetAll" => store.forget_all().map_or(RESET_FAILED, |_| RULES_RESET),
        _ => return false,
    };
    let audit = AuditLog::at(paths.audit_file()).tail(AUDIT_LIMIT);
    let page = json!({ "rules": store.rules(), "audit": audit, "status": status });
    emit(app, APPROVALS_EVENT, page);
    true
}

fn remove_rule(store: &ApprovalStore, payload: &Value) -> &'static str {
    let tool = payload["tool"].as_str().unwrap_or_default();
    let host = payload["host"].as_str().unwrap_or_default();
    store
        .remove(tool, host)
        .map_or(REMOVE_FAILED, |_| RULE_REMOVED)
}
