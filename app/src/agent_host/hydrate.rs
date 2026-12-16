use serde_json::{Value, json};
use tauri::{AppHandle, Manager};

use super::AgentHost;
use super::panel_ui::emit_hydrate;

const IDLE_STATUS: &str = "Idle";
const FIRST_CYCLE: u32 = 1;

pub fn current_payload(app: &AppHandle) -> Value {
    let host = app.state::<AgentHost>();
    let payload = host.runtime().as_ref().map(|rt| rt.hydrate_payload());
    payload.unwrap_or_else(idle_payload)
}

pub fn send_hydrate(app: &AppHandle) {
    let payload = current_payload(app);
    remember(app, &payload);
    emit_hydrate(app, &payload);
}

pub fn send_hydrate_if_changed(app: &AppHandle) {
    let payload = current_payload(app);
    if remember(app, &payload) {
        emit_hydrate(app, &payload);
    }
}

fn remember(app: &AppHandle, payload: &Value) -> bool {
    let host = app.state::<AgentHost>();
    let mut last = host
        .last_hydrate
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    if *last == *payload {
        return false;
    }
    *last = payload.clone();
    true
}

fn idle_payload() -> Value {
    json!({
        "status": IDLE_STATUS,
        "running": false,
        "paused": false,
        "question": Value::Null,
        "milestones": [],
        "cycle": FIRST_CYCLE,
        "pending": Value::Null,
    })
}
