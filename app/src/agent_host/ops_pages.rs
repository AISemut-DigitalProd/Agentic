use serde_json::Value;
use tauri::AppHandle;

use super::{
    ops_extras, ops_pages_approvals, ops_pages_history, ops_pages_memory, ops_pages_runs,
    ops_pages_settings, ops_pages_usage,
};

pub fn handle(app: &AppHandle, op: &str, payload: &Value) -> bool {
    ops_pages_runs::handle(app, op, payload)
        || ops_pages_memory::handle(app, op, payload)
        || ops_pages_history::handle(app, op, payload)
        || ops_pages_usage::handle(app, op)
        || ops_pages_approvals::handle(app, op, payload)
        || ops_pages_settings::handle(app, op, payload)
        || ops_extras::handle(app, op, payload)
}

pub fn purge_on_start(app: &AppHandle) {
    ops_pages_memory::purge_on_start(app);
}
