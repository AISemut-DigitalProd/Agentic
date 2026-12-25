use std::path::Path;
use std::time::Instant;

use agentic_core::checkpoint::{RollbackService, RunStore, unix_seconds};
use agentic_core::replay::{ReplayStore, StepRecord, resume_from_step};
use serde_json::{Value, json};
use tauri::{AppHandle, Manager};

use super::AgentHost;
use super::panel_ui::emit;
use super::shadow_setup::shadow_checkpoints;
use super::thread_ops::start_new_thread;
use crate::state::AppState;
use crate::tabs::pin_agent_to_active;

const LIST_OP: &str = "replayList";
const STEPS_OP: &str = "replaySteps";
const UNDO_OP: &str = "replayUndo";
const RESUME_OP: &str = "replayResume";
const RUN_KEY: &str = "runId";
const STEP_KEY: &str = "step";
const INSTRUCTION_KEY: &str = "instruction";
const RUN_FILE_EXTENSION: &str = "json";
const JPEG_DATA_URL_PREFIX: &str = "data:image/jpeg;base64,";
const DEFAULT_INSTRUCTION: &str = "Continue the task from this step.";
const MISSING_RUN: &str = "a run id is required";
const MISSING_STEP: &str = "a step number is required";
const UNKNOWN_STEP: &str = "that step was not recorded";
const AGENT_BUSY: &str = "the agent is running, stop it first";
const NO_RUNTIME: &str = "the agent is not ready yet";
const RESUME_REFUSED: &str = "the run could not be resumed";
const RESUME_SAVE_FAILED: &str = "the resume point could not be saved";

pub fn handle(app: &AppHandle, op: &str, payload: &Value) -> bool {
    let (event, result) = match op {
        LIST_OP => (LIST_OP, list(app)),
        STEPS_OP => (STEPS_OP, with_run(payload, |run| steps(app, run))),
        UNDO_OP => (
            UNDO_OP,
            with_step(payload, |run, step| undo(app, run, step)),
        ),
        RESUME_OP => (
            RESUME_OP,
            with_step(payload, |run, step| resume(app, run, step, payload)),
        ),
        _ => return false,
    };
    emit(app, event, result);
    true
}

fn with_run(payload: &Value, action: impl FnOnce(&str) -> Value) -> Value {
    match payload[RUN_KEY].as_str().filter(|id| !id.is_empty()) {
        Some(run) => action(run),
        None => json!({"ok": false, "error": MISSING_RUN}),
    }
}

fn with_step(payload: &Value, action: impl FnOnce(&str, u32) -> Value) -> Value {
    with_run(payload, |run| {
        match payload[STEP_KEY]
            .as_u64()
            .and_then(|n| u32::try_from(n).ok())
        {
            Some(step) => action(run, step),
            None => json!({"ok": false, "error": MISSING_STEP}),
        }
    })
}

fn store(app: &AppHandle) -> ReplayStore {
    ReplayStore::at(app.state::<AppState>().paths.replay_dir())
}

fn list(app: &AppHandle) -> Value {
    let store = store(app);
    let runs_dir = app.state::<AppState>().paths.runs_dir();
    let mut runs = store.usage();
    runs.sort_by_key(|run| std::cmp::Reverse(run.newest_at));
    let items: Vec<Value> = runs
        .iter()
        .map(|run| {
            let task = run_task(&runs_dir, &run.run_id);
            json!({
                "run_id": run.run_id,
                "bytes": run.bytes,
                "newest_at": run.newest_at,
                "step_count": store.timeline(&run.run_id).len(),
                "task": task,
            })
        })
        .collect();
    json!({"ok": true, "runs": items})
}

fn run_task(runs_dir: &Path, run: &str) -> Option<String> {
    RunStore::load(&runs_dir.join(run).with_extension(RUN_FILE_EXTENSION))
        .map(|checkpoint| checkpoint.task)
        .filter(|task| !task.trim().is_empty())
}

fn steps(app: &AppHandle, run: &str) -> Value {
    let items: Vec<Value> = store(app).steps(run).iter().map(step_json).collect();
    json!({"ok": true, "run_id": run, "steps": items})
}

fn step_json(record: &StepRecord) -> Value {
    let mut item = serde_json::to_value(record.summary()).unwrap_or(Value::Null);
    item["thumbnail"] = record
        .screenshot_jpeg_base64
        .as_ref()
        .map(|jpeg| format!("{JPEG_DATA_URL_PREFIX}{jpeg}"))
        .into();
    item
}

fn undo(app: &AppHandle, run: &str, step: u32) -> Value {
    let paths = app.state::<AppState>().paths.clone();
    let shadow = shadow_checkpoints(&paths);
    let replay = ReplayStore::at(paths.replay_dir());
    let service = RollbackService {
        replay: &replay,
        shadow: &shadow,
    };
    json!({"ok": true, "run_id": run, "step": step, "report": service.rollback(run, step)})
}

fn resume(app: &AppHandle, run: &str, step: u32, payload: &Value) -> Value {
    let instruction = payload[INSTRUCTION_KEY]
        .as_str()
        .filter(|text| !text.trim().is_empty())
        .unwrap_or(DEFAULT_INSTRUCTION);
    let state = app.state::<AppState>();
    let Some(mut plan) = resume_from_step(&store(app), run, step, instruction, unix_seconds())
    else {
        return json!({"ok": false, "error": UNKNOWN_STEP});
    };
    let original_task = run_task(&state.paths.runs_dir(), run);
    if instruction == DEFAULT_INSTRUCTION {
        if let Some(task) = &original_task {
            plan.checkpoint.task.clone_from(task);
        }
    }
    let runs = RunStore::at(state.paths.runs_dir());
    let path = runs.new_run_file();
    if runs.save(&path, &plan.checkpoint).is_err() {
        return json!({"ok": false, "error": RESUME_SAVE_FAILED});
    }
    let host = app.state::<AgentHost>();
    if let Some(error) = agent_unavailable(&host) {
        return json!({"ok": false, "error": error});
    }
    start_new_thread(app);
    state.guards().clear();
    pin_agent_to_active(app);
    let resumed = host
        .runtime()
        .as_mut()
        .is_some_and(|runtime| runtime.resume_run_file(&path, Instant::now()));
    if !resumed {
        return json!({"ok": false, "error": RESUME_REFUSED});
    }
    host.session().set_title_hint(original_task);
    json!({
        "ok": true,
        "run_id": run,
        "step": step,
        "url": plan.url,
        "replayed_irreversible": plan.replayed_irreversible,
    })
}

fn agent_unavailable(host: &AgentHost) -> Option<&'static str> {
    match host.runtime().as_ref() {
        None => Some(NO_RUNTIME),
        Some(runtime) if runtime.state.running => Some(AGENT_BUSY),
        Some(_) => None,
    }
}
