use std::time::Instant;

use agentic_core::approval::{ApprovalStore, AuditLog};
use agentic_core::write_approval::{PendingStore, Subsystem};
use serde_json::{Value, json};
use tauri::{AppHandle, Manager};

use super::AgentHost;
use super::panel_ui::emit;
use crate::state::AppState;

const APPROVALS_EVENT: &str = "apprRender";
const AUDIT_LIMIT: usize = 40;
const RULE_REMOVED: &str = "Permission forgotten. The agent will ask again for this action.";
const RULES_RESET: &str = "All saved permissions have been forgotten.";
const RESET_FAILED: &str = "Failed to forget saved permissions. Try again.";
const REMOVE_FAILED: &str = "Failed to remove this permission. Try again.";
const WRITE_APPROVED: &str = "Write approved and saved.";
const WRITE_DISCARDED: &str = "Tulisan dibuang.";
const WRITE_FAILED: &str = "Pending write not found or agent is not ready.";
const NO_STATUS: &str = "";

pub fn handle(app: &AppHandle, op: &str, payload: &Value) -> bool {
    let paths = &app.state::<AppState>().paths;
    let store = ApprovalStore::at(paths.approvals_file());
    let status = match op {
        "apprPage" => NO_STATUS,
        "apprRemove" => remove_rule(&store, payload),
        "apprForgetAll" => store.forget_all().map_or(RESET_FAILED, |_| RULES_RESET),
        "apprWriteApprove" => resolve_write(app, payload, true),
        "apprWriteDiscard" => resolve_write(app, payload, false),
        _ => return false,
    };
    let audit = AuditLog::at(paths.audit_file()).tail(AUDIT_LIMIT);
    let pending = pending_writes(&PendingStore::new(&paths.pending_writes_dir()));
    let page =
        json!({ "rules": store.rules(), "audit": audit, "pending": pending, "status": status });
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

fn pending_writes(store: &PendingStore) -> Vec<Value> {
    Subsystem::ALL
        .into_iter()
        .flat_map(|subsystem| store.list_pending(subsystem))
        .map(|write| {
            json!({
                "id": write.id,
                "subsystem": write.subsystem.as_str(),
                "summary": write.summary,
                "background": write.origin.is_background(),
            })
        })
        .collect()
}

fn resolve_write(app: &AppHandle, payload: &Value, approve: bool) -> &'static str {
    let id = payload["id"].as_str().unwrap_or_default();
    let name = payload["subsystem"].as_str().unwrap_or_default();
    let Some(subsystem) = Subsystem::ALL
        .into_iter()
        .find(|subsystem| subsystem.as_str() == name)
    else {
        return WRITE_FAILED;
    };
    let host = app.state::<AgentHost>();
    let mut guard = host.runtime();
    let Some(runtime) = guard.as_mut() else {
        return WRITE_FAILED;
    };
    let resolved = if approve {
        runtime.approve_pending_write(subsystem, id, Instant::now())
    } else {
        runtime.discard_pending_write(subsystem, id)
    };
    match (resolved, approve) {
        (false, _) => WRITE_FAILED,
        (true, true) => WRITE_APPROVED,
        (true, false) => WRITE_DISCARDED,
    }
}
