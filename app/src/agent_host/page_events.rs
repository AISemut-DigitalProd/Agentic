use serde_json::json;
use tauri::{AppHandle, Manager};

use super::HostRuntime;
use super::panel_ui::emit_log;
use crate::state::AppState;

pub fn deliver_page_events(app: &AppHandle, runtime: &mut HostRuntime) {
    let state = app.state::<AppState>();
    state.set_agent_running(runtime.state.running);
    if runtime.state.awaiting_completion {
        return;
    }
    let events = state.guards().drain();
    for event in events {
        emit_log(app, &format!("🪟 {event}"));
        if runtime.state.running {
            runtime
                .state
                .messages
                .push(json!({"role": "user", "content": event}));
        }
    }
}
