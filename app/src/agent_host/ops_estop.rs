use agentic_core::scheduler::{ClockPort, UtcClock};
use agentic_core::ui_text;
use serde_json::{Value, json};
use tauri::{AppHandle, Manager};

use super::AgentHost;
use super::automation_setup::app_estop;
use super::panel_ui::{emit, emit_log};
use crate::state::AppState;

const ON_OP: &str = "agentEstopOn";
const OFF_OP: &str = "agentEstopOff";
const STATUS_OP: &str = "agentEstopStatus";
const STATUS_EVENT: &str = "estopStatus";
const REASON_KEY: &str = "reason";
const PANEL_REASON: &str = "panel";

pub fn handle(app: &AppHandle, op: &str, payload: &Value) -> bool {
    let result = match op {
        ON_OP => engage(app, payload[REASON_KEY].as_str().unwrap_or(PANEL_REASON)),
        OFF_OP => release(app),
        STATUS_OP => Ok(()),
        _ => return false,
    };
    if let Err(error) = result {
        emit_log(
            app,
            &ui_text::render(ui_text::ESTOP_FAILED_LOG, &[("error", &error)]),
        );
    }
    emit(app, STATUS_EVENT, status(app));
    true
}

fn engage(app: &AppHandle, reason: &str) -> Result<(), String> {
    if let Some(runtime) = app.state::<AgentHost>().runtime().as_mut() {
        return runtime.engage_estop(reason);
    }
    app_estop(&app.state::<AppState>().paths).engage(reason, UtcClock.now_unix())
}

fn release(app: &AppHandle) -> Result<(), String> {
    if let Some(runtime) = app.state::<AgentHost>().runtime().as_mut() {
        return runtime.release_estop();
    }
    app_estop(&app.state::<AppState>().paths).disengage()
}

fn status(app: &AppHandle) -> Value {
    let stop = app_estop(&app.state::<AppState>().paths);
    match stop.state() {
        Some(state) => {
            json!({"engaged": true, "reason": state.reason, "engagedAt": state.engaged_at})
        }
        None => json!({"engaged": false}),
    }
}
