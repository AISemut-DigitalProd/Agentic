use agentic_core::memory::{MemoryStore, MemoryTarget};
use serde_json::Value;
use tauri::{AppHandle, Manager};

use super::panel_ui::{emit, emit_log};
use crate::state::AppState;

const MEMORY_RENDER_EVENT: &str = "memRender";

pub fn handle(app: &AppHandle, op: &str, payload: &Value) -> bool {
    let store = memory_store(app);
    let target = requested_target(payload);
    let outcome = match op {
        "memList" => Ok(()),
        "memDel" => delete_entry(&store, target, payload),
        "memClear" => store.clear(target),
        _ => return false,
    };
    if let Err(error) = outcome {
        emit_log(app, &format!("⚠ {error}"));
    }
    emit(app, MEMORY_RENDER_EVENT, store.list(target));
    true
}

fn memory_store(app: &AppHandle) -> MemoryStore {
    MemoryStore::at(app.state::<AppState>().paths.memory_dir())
}

fn requested_target(payload: &Value) -> MemoryTarget {
    payload["target"]
        .as_str()
        .map_or(MemoryTarget::Memory, MemoryTarget::parse)
}

fn delete_entry(store: &MemoryStore, target: MemoryTarget, payload: &Value) -> Result<(), String> {
    let Some(index) = payload["i"].as_u64() else {
        return Ok(());
    };
    store.remove_at(target, index as usize).map(|_| ())
}
