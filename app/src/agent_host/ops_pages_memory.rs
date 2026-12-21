use agentic_core::checkpoint::{RunStore, SessionHit, unix_seconds};
use agentic_core::memory::{MemoryStore, MemoryTarget};
use agentic_core::settings::{load_settings, save_settings};
use serde_json::{Value, json};
use tauri::{AppHandle, Manager};

use super::panel_ui::{emit, emit_log};
use crate::state::AppState;

const SEARCH_EVENT: &str = "memSearchRender";
const OPEN_EVENT: &str = "memOpenRender";
const PURGE_EVENT: &str = "memPurgeRender";
const MEMORY_RENDER_EVENT: &str = "memRender";
const SESSION_HIT_LIMIT: usize = 20;
const SEARCH_TARGETS: [MemoryTarget; 2] = [MemoryTarget::Memory, MemoryTarget::User];
const USER_TARGET_NAME: &str = "user";
const MEMORY_TARGET_NAME: &str = "memory";

pub fn handle(app: &AppHandle, op: &str, payload: &Value) -> bool {
    match op {
        "memSearch" => search(app, payload["q"].as_str().unwrap_or_default()),
        "memOpen" => open(app, payload),
        "memPurge" => purge(app, payload["days"].as_u64()),
        _ => return false,
    }
    true
}

pub fn purge_on_start(app: &AppHandle) {
    let days = load_settings(&app.state::<AppState>().paths).memory_retention_days;
    if let Err(error) = memory_store(app).purge_older_than(days, unix_seconds()) {
        emit_log(app, &format!("⚠ {error}"));
    }
}

fn memory_store(app: &AppHandle) -> MemoryStore {
    MemoryStore::at(app.state::<AppState>().paths.memory_dir())
}

fn target_name(target: MemoryTarget) -> &'static str {
    match target {
        MemoryTarget::User => USER_TARGET_NAME,
        MemoryTarget::Memory => MEMORY_TARGET_NAME,
    }
}

fn search(app: &AppHandle, query: &str) {
    let needle = query.trim().to_lowercase();
    let store = memory_store(app);
    let entries: Vec<Value> = SEARCH_TARGETS
        .into_iter()
        .flat_map(|target| {
            let needle = needle.clone();
            store
                .list(target)
                .into_iter()
                .enumerate()
                .filter(move |(_, text)| text.to_lowercase().contains(&needle))
                .map(
                    move |(i, text)| json!({ "target": target_name(target), "i": i, "text": text }),
                )
        })
        .collect();
    let sessions: Vec<Value> = RunStore::at(app.state::<AppState>().paths.runs_dir())
        .search(&needle, SESSION_HIT_LIMIT)
        .unwrap_or_default()
        .iter()
        .map(session_json)
        .collect();
    let retention_days = load_settings(&app.state::<AppState>().paths).memory_retention_days;
    let results = json!({
        "q": query,
        "entries": entries,
        "sessions": sessions,
        "retentionDays": retention_days,
    });
    emit(app, SEARCH_EVENT, results);
}

fn session_json(hit: &SessionHit) -> Value {
    json!({ "id": hit.id, "task": hit.task, "status": hit.status, "snippet": hit.snippet })
}

fn open(app: &AppHandle, payload: &Value) {
    let target = payload["target"]
        .as_str()
        .map_or(MemoryTarget::Memory, MemoryTarget::parse);
    let index = payload["i"].as_u64().unwrap_or_default() as usize;
    let text = memory_store(app).list(target).into_iter().nth(index);
    let entry = json!({ "target": target_name(target), "i": index, "text": text });
    emit(app, OPEN_EVENT, entry);
}

fn purge(app: &AppHandle, requested_days: Option<u64>) {
    let paths = &app.state::<AppState>().paths;
    let mut settings = load_settings(paths);
    if let Some(days) = requested_days.and_then(|days| u32::try_from(days).ok()) {
        settings.memory_retention_days = days;
        if let Err(error) = save_settings(paths, &settings) {
            emit_log(app, &format!("⚠ {error}"));
        }
    }
    let days = settings.memory_retention_days;
    let store = memory_store(app);
    let outcome = store.purge_older_than(days, unix_seconds());
    let (removed, error) = match outcome {
        Ok(removed) => (removed, None),
        Err(error) => (0, Some(error)),
    };
    emit(
        app,
        PURGE_EVENT,
        json!({ "days": days, "removed": removed, "error": error }),
    );
    emit(app, MEMORY_RENDER_EVENT, store.list(MemoryTarget::Memory));
}
