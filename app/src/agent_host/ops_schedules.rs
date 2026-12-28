use agentic_core::scheduler::{ScheduledJob, Scheduler};
use agentic_core::watch::is_watch_job;
use serde_json::{Value, json};
use tauri::{AppHandle, Manager};

use super::automation_setup::automation_scheduler;
use super::panel_ui::emit;
use crate::state::AppState;

const LIST_OP: &str = "schedList";
const ADD_OP: &str = "schedAdd";
const REMOVE_OP: &str = "schedRemove";
const TOGGLE_OP: &str = "schedToggle";
const SCHEDULES_EVENT: &str = "schedules";
const UNKNOWN_JOB: &str = "Jadwal tidak ditemukan.";

pub fn handle(app: &AppHandle, op: &str, payload: &Value) -> bool {
    if !matches!(op, LIST_OP | ADD_OP | REMOVE_OP | TOGGLE_OP) {
        return false;
    }
    let scheduler = automation_scheduler(&app.state::<AppState>().paths);
    let outcome = match op {
        ADD_OP => add(&scheduler, payload),
        REMOVE_OP => remove(&scheduler, payload),
        TOGGLE_OP => toggle(&scheduler, payload),
        _ => Ok(()),
    };
    emit(app, SCHEDULES_EVENT, render(&scheduler, outcome));
    true
}

fn text<'a>(payload: &'a Value, key: &str) -> &'a str {
    payload[key].as_str().unwrap_or_default().trim()
}

fn add(scheduler: &Scheduler, payload: &Value) -> Result<(), String> {
    scheduler
        .add(text(payload, "expr"), text(payload, "prompt"))
        .map(|_| ())
}

fn remove(scheduler: &Scheduler, payload: &Value) -> Result<(), String> {
    let removed = scheduler.remove(text(payload, "id"));
    removed.then_some(()).ok_or_else(|| UNKNOWN_JOB.to_string())
}

fn toggle(scheduler: &Scheduler, payload: &Value) -> Result<(), String> {
    let enabled = payload["enabled"].as_bool().unwrap_or_default();
    let changed = scheduler.set_enabled(text(payload, "id"), enabled);
    changed.then_some(()).ok_or_else(|| UNKNOWN_JOB.to_string())
}

fn render(scheduler: &Scheduler, outcome: Result<(), String>) -> Value {
    let jobs: Vec<Value> = scheduler
        .list()
        .iter()
        .filter(|job| !is_watch_job(job))
        .map(job_json)
        .collect();
    match outcome {
        Ok(()) => json!({"ok": true, "jobs": jobs}),
        Err(error) => json!({"ok": false, "error": error, "jobs": jobs}),
    }
}

fn job_json(job: &ScheduledJob) -> Value {
    json!({
        "id": job.id,
        "expr": job.expr,
        "prompt": job.prompt,
        "enabled": job.enabled,
        "lastRunAt": job.last_run_at,
        "nextRunAt": job.next_run_at,
    })
}
