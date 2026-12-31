use agentic_core::curator::{CuratorState, TransitionCounts};
use serde_json::{Value, json};
use tauri::{AppHandle, Manager};

use super::automation_setup::app_curator;
use super::panel_ui::emit;
use crate::state::AppState;

const STATUS_OP: &str = "curatorStatus";
const RUN_NOW_OP: &str = "curatorRunNow";
const SET_PAUSED_OP: &str = "curatorSetPaused";
const STATUS_EVENT: &str = "curatorStatus";
const PAUSED_KEY: &str = "paused";

pub fn handle(app: &AppHandle, op: &str, payload: &Value) -> bool {
    let curator = app_curator(&app.state::<AppState>().paths);
    let counts = match op {
        STATUS_OP => None,
        RUN_NOW_OP => Some(curator.run_now()),
        SET_PAUSED_OP => {
            curator.set_paused(payload[PAUSED_KEY].as_bool().unwrap_or_default());
            None
        }
        _ => return false,
    };
    emit(app, STATUS_EVENT, status_json(&curator.state(), counts));
    true
}

fn status_json(state: &CuratorState, counts: Option<TransitionCounts>) -> Value {
    let mut status = json!({
        "paused": state.paused,
        "lastRunAt": state.last_run_at,
        "runCount": state.run_count,
    });
    if let Some(counts) = counts {
        status["lastResult"] = json!({
            "checked": counts.checked,
            "seeded": counts.seeded,
            "markedStale": counts.marked_stale,
            "archived": counts.archived,
            "reactivated": counts.reactivated,
        });
    }
    status
}
