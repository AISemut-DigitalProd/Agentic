use agentic_core::scheduler::{ScheduledJob, Scheduler, WorkflowEdge, WorkflowStep};
use agentic_core::watch::is_watch_job;
use serde_json::{Value, json};
use tauri::{AppHandle, Manager};

use super::automation_setup::automation_scheduler;
use super::ops::resume_chat;
use super::panel_ui::emit;
use crate::state::AppState;

const LIST_OP: &str = "schedList";
const ADD_OP: &str = "schedAdd";
const UPDATE_OP: &str = "schedUpdate";
const REMOVE_OP: &str = "schedRemove";
const TOGGLE_OP: &str = "schedToggle";
const RUN_NOW_OP: &str = "schedRunNow";
const SCHEDULES_EVENT: &str = "schedules";
const UNKNOWN_JOB: &str = "Schedule not found.";

pub fn handle(app: &AppHandle, op: &str, payload: &Value) -> bool {
    if !matches!(
        op,
        LIST_OP | ADD_OP | UPDATE_OP | REMOVE_OP | TOGGLE_OP | RUN_NOW_OP
    ) {
        return false;
    }
    let scheduler = automation_scheduler(&app.state::<AppState>().paths);
    let mut ran_id: Option<String> = None;
    let mut ran_has_workflow = false;
    let outcome = match op {
        ADD_OP => add(&scheduler, payload),
        UPDATE_OP => update(&scheduler, payload),
        REMOVE_OP => remove(&scheduler, payload),
        TOGGLE_OP => toggle(&scheduler, payload),
        RUN_NOW_OP => run_now(app, &scheduler, payload).map(|(id, has_wf)| {
            ran_id = Some(id);
            ran_has_workflow = has_wf;
        }),
        _ => Ok(()),
    };
    emit(app, SCHEDULES_EVENT, render(&scheduler, outcome, ran_id, ran_has_workflow));
    true
}

fn text<'a>(payload: &'a Value, key: &str) -> &'a str {
    payload[key].as_str().unwrap_or_default().trim()
}

fn parse_workflow(payload: &Value) -> Vec<WorkflowStep> {
    let Some(arr) = payload["workflow"].as_array() else {
        return Vec::new();
    };
    arr.iter()
        .filter_map(|v| serde_json::from_value::<WorkflowStep>(v.clone()).ok())
        .collect()
}

fn parse_edges(payload: &Value) -> Vec<WorkflowEdge> {
    let Some(arr) = payload["edges"].as_array() else {
        return Vec::new();
    };
    arr.iter()
        .filter_map(|v| serde_json::from_value::<WorkflowEdge>(v.clone()).ok())
        .collect()
}

fn add(scheduler: &Scheduler, payload: &Value) -> Result<(), String> {
    let workflow = parse_workflow(payload);
    let edges = parse_edges(payload);
    scheduler
        .add_with_workflow(
            text(payload, "expr"),
            text(payload, "name"),
            text(payload, "startUrl"),
            text(payload, "prompt"),
            workflow,
            edges,
        )
        .map(|_| ())
}

fn update(scheduler: &Scheduler, payload: &Value) -> Result<(), String> {
    let workflow = parse_workflow(payload);
    let edges = parse_edges(payload);
    scheduler
        .update_job(
            text(payload, "id"),
            text(payload, "expr"),
            text(payload, "name"),
            text(payload, "startUrl"),
            text(payload, "prompt"),
            workflow,
            edges,
        )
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

fn run_now(app: &AppHandle, scheduler: &Scheduler, payload: &Value) -> Result<(String, bool), String> {
    let id = text(payload, "id");
    let Some(job) = scheduler.find(id) else {
        return Err(UNKNOWN_JOB.to_string());
    };
    let compiled = job.compile_agent_prompt();
    if compiled.trim().is_empty() {
        return Err("Schedule has no prompt or workflow steps.".into());
    }
    let has_wf = !job.workflow.is_empty();
    resume_chat(app, &json!({ "text": compiled }));
    Ok((job.id, has_wf))
}

fn render(
    scheduler: &Scheduler,
    outcome: Result<(), String>,
    ran_id: Option<String>,
    ran_has_workflow: bool,
) -> Value {
    let jobs: Vec<Value> = scheduler
        .list()
        .iter()
        .filter(|job| !is_watch_job(job))
        .map(job_json)
        .collect();
    match outcome {
        Ok(()) => json!({ "ok": true, "jobs": jobs, "ranId": ran_id, "ranHasWorkflow": ran_has_workflow }),
        Err(error) => json!({ "ok": false, "error": error, "jobs": jobs }),
    }
}

fn job_json(job: &ScheduledJob) -> Value {
    json!({
        "id": job.id,
        "expr": job.expr,
        "name": job.name,
        "startUrl": job.start_url,
        "prompt": job.prompt,
        "workflow": job.workflow,
        "edges": job.edges,
        "enabled": job.enabled,
        "lastRunAt": job.last_run_at,
        "nextRunAt": job.next_run_at,
    })
}
