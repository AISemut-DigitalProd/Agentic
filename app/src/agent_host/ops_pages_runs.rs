use std::path::Path;
use std::time::Instant;

use agentic_core::checkpoint::RunStore;
use serde_json::Value;
use tauri::{AppHandle, Manager};

use super::AgentHost;
use super::panel_ui::{emit, emit_log};
use super::thread_ops::start_new_thread;
use crate::state::AppState;
use crate::tabs::pin_agent_to_active;

const RUNS_EVENT: &str = "agentRunsRender";
const RESUME_WHILE_RUNNING: &str = "Stop the running agent before resuming another run.";

pub fn handle(app: &AppHandle, op: &str, payload: &Value) -> bool {
    match op {
        "agentRuns" => {}
        "agentRunResume" => resume(app, payload["path"].as_str().unwrap_or_default()),
        _ => return false,
    }
    let runs = RunStore::at(app.state::<AppState>().paths.runs_dir()).runs();
    emit(app, RUNS_EVENT, runs);
    true
}

fn resume(app: &AppHandle, path: &str) {
    let host = app.state::<AgentHost>();
    if host.runtime().as_ref().is_some_and(|rt| rt.state.running) {
        emit_log(app, RESUME_WHILE_RUNNING);
        return;
    }
    start_new_thread(app);
    let resumed = host
        .runtime()
        .as_mut()
        .is_some_and(|rt| rt.resume_run_file(Path::new(path), Instant::now()));
    if resumed {
        let task = RunStore::load(Path::new(path)).map(|checkpoint| checkpoint.task);
        host.session()
            .set_title_hint(task.filter(|task| !task.trim().is_empty()));
        app.state::<AppState>().guards().clear();
        pin_agent_to_active(app);
    }
}
