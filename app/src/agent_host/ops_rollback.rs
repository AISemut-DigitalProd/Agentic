use agentic_core::checkpoint::{RollbackService, RunStore};
use agentic_core::replay::ReplayStore;
use serde_json::{Value, json};
use tauri::{AppHandle, Manager};

use super::panel_ui::emit;
use super::shadow_setup::shadow_checkpoints;
use crate::state::AppState;

const RUNS_OP: &str = "rollbackRuns";
const LIST_OP: &str = "listCheckpoints";
const ROLLBACK_OP: &str = "rollbackToStep";
const RUNS_EVENT: &str = "rollbackRuns";
const LIST_EVENT: &str = "checkpointList";
const ROLLBACK_EVENT: &str = "rollbackResult";
const SESSION_KEY: &str = "session";
const STEP_KEY: &str = "step";
const MISSING_SESSION: &str = "a session is required";
const MISSING_STEP: &str = "a step number is required";

pub fn handle(app: &AppHandle, op: &str, payload: &Value) -> bool {
    match op {
        RUNS_OP => emit(app, RUNS_EVENT, runs(app)),
        LIST_OP => emit(app, LIST_EVENT, list(app, payload)),
        ROLLBACK_OP => emit(app, ROLLBACK_EVENT, rollback(app, payload)),
        _ => return false,
    }
    true
}

fn runs(app: &AppHandle) -> Value {
    let paths = app.state::<AppState>().paths.clone();
    let shadow = shadow_checkpoints(&paths);
    let runs: Vec<Value> = RunStore::at(paths.runs_dir())
        .runs()
        .iter()
        .filter_map(|run| {
            let session = run.path.file_stem()?.to_string_lossy().into_owned();
            let checkpoints = shadow.checkpointed_steps(&session).len();
            (checkpoints > 0).then(|| {
                json!({"session": session, "task": run.task, "at": run.at, "checkpoints": checkpoints})
            })
        })
        .collect();
    json!({"ok": true, "runs": runs})
}

fn list(app: &AppHandle, payload: &Value) -> Value {
    let Some(session) = payload[SESSION_KEY].as_str().filter(|id| !id.is_empty()) else {
        return json!({"ok": false, "error": MISSING_SESSION});
    };
    let paths = app.state::<AppState>().paths.clone();
    let shadow = shadow_checkpoints(&paths);
    json!({"ok": true, "session": session, "checkpoints": shadow.checkpointed_steps(session)})
}

fn rollback(app: &AppHandle, payload: &Value) -> Value {
    let Some(session) = payload[SESSION_KEY].as_str().filter(|id| !id.is_empty()) else {
        return json!({"ok": false, "error": MISSING_SESSION});
    };
    let Some(step) = payload[STEP_KEY]
        .as_u64()
        .and_then(|n| u32::try_from(n).ok())
    else {
        return json!({"ok": false, "error": MISSING_STEP});
    };
    let paths = app.state::<AppState>().paths.clone();
    let shadow = shadow_checkpoints(&paths);
    let replay = ReplayStore::at(paths.replay_dir());
    let service = RollbackService {
        replay: &replay,
        shadow: &shadow,
    };
    json!({"ok": true, "session": session, "step": step, "report": service.rollback(session, step)})
}
