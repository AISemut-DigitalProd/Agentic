use std::sync::Arc;

use agentic_core::orchestration::{
    OrchestrationHub, WorkflowSpec, execute_workflow, parse_mentions,
};
use serde_json::{Value, json};
use tauri::{AppHandle, Manager};

use crate::agent_host::actions::orchestrate::{
    AppLlmExecutor, call_worker_llm, emit_orchestrate_snapshot, run_parallel_batch,
};
use crate::state::AppState;

pub fn handle(app: &AppHandle, op: &str, payload: &Value) -> bool {
    match op {
        "orchestratePage" => emit_orchestrate_snapshot(app, None, None),
        "orchestrateRunParallel" => ui_run_parallel(app, payload),
        "orchestrateRunWorkflow" => ui_run_workflow(app, payload),
        "orchestrateSwarm" => ui_swarm(app, payload),
        _ => return false,
    }
    true
}

fn ui_run_parallel(app: &AppHandle, payload: &Value) {
    let tasks: Vec<(String, String, String, String)> = payload["tasks"]
        .as_array()
        .map(|arr| {
            arr.iter()
                .filter_map(|t| {
                    let goal = t["goal"].as_str()?.trim().to_string();
                    if goal.is_empty() { return None; }
                    Some((
                        t["role"].as_str().unwrap_or("worker").to_string(),
                        goal,
                        t["context"].as_str().unwrap_or_default().to_string(),
                        t["model"].as_str().unwrap_or_default().to_string(),
                    ))
                })
                .collect()
        })
        .unwrap_or_default();
    if tasks.is_empty() {
        return emit_orchestrate_snapshot(app, None, Some("Add at least one subagent task.".into()));
    }
    let max_conc = payload["maxConcurrency"].as_u64().unwrap_or(3) as usize;
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        let _ = run_parallel_batch(app, tasks, max_conc).await;
    });
}

fn ui_run_workflow(app: &AppHandle, payload: &Value) {
    let raw = payload["spec"].clone();
    let spec: Result<WorkflowSpec, _> = if let Some(s) = raw.as_str() {
        serde_json::from_str(s)
    } else {
        serde_json::from_value(raw)
    };
    let Ok(spec) = spec else {
        return emit_orchestrate_snapshot(app, None, Some("Invalid Workflow JSON spec.".into()));
    };
    let paths = app.state::<AppState>().paths.clone();
    let wf_id = OrchestrationHub::global().next_id("wf");
    emit_orchestrate_snapshot(app, Some(format!("Running workflow '{}'...", spec.name)), None);
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        let report = execute_workflow(wf_id, spec, Arc::new(AppLlmExecutor { paths })).await;
        let name = report.name.clone();
        OrchestrationHub::global().push_workflow(report);
        emit_orchestrate_snapshot(&app, Some(format!("Workflow '{name}' finished.")), None);
    });
}

fn ui_swarm(app: &AppHandle, payload: &Value) {
    let app = app.clone();
    let payload = payload.clone();
    tauri::async_runtime::spawn(async move {
        let _ = apply_swarm_action(app, payload).await;
    });
}

pub async fn apply_swarm_action(app: AppHandle, payload: Value) -> String {
    let act = payload["action"].as_str().unwrap_or("status");
    let hub = OrchestrationHub::global();
    match act {
        "title" => {
            let t = payload["title"].as_str().unwrap_or_default();
            hub.swarm.lock().unwrap_or_else(|e| e.into_inner()).set_title(t);
            emit_orchestrate_snapshot(&app, Some(format!("Swarm title set to '{t}'.")), None);
            format!("Swarm title set to '{t}'.")
        }
        "add" => {
            let name = payload["name"].as_str().unwrap_or_default();
            let role = payload["role"].as_str().unwrap_or("worker");
            let model = payload["model"].as_str().unwrap_or_default();
            let brief = payload["brief"].as_str().unwrap_or_default();
            let added = hub.swarm.lock().unwrap_or_else(|e| e.into_inner()).add_member(name, role, model, brief);
            match added {
                Ok(member) => {
                    emit_orchestrate_snapshot(&app, Some(format!("Spawned @{} ({}).", member.name, member.role)), None);
                    if !member.brief.is_empty() {
                        let reply = wake_swarm_worker(&app, &member.name, &member.brief).await;
                        format!("Spawned @{} and completed brief:\n{reply}", member.name)
                    } else {
                        format!("Spawned @{} ({}).", member.name, member.role)
                    }
                }
                Err(err) => {
                    emit_orchestrate_snapshot(&app, None, Some(err.clone()));
                    err
                }
            }
        }
        "post" => {
            let from = payload["from"].as_str().unwrap_or("coordinator");
            let body = payload["message"].as_str().unwrap_or_default().trim();
            if body.is_empty() {
                return "Message body is required.".into();
            }
            let msg = hub.swarm.lock().unwrap_or_else(|e| e.into_inner()).post(from, body);
            emit_orchestrate_snapshot(&app, Some("Posted to Swarm board.".into()), None);
            let targets = parse_mentions(&msg.body);
            let mut replies = Vec::new();
            for target in targets {
                let res = wake_swarm_worker(&app, &target, body).await;
                replies.push(format!("@{target}: {res}"));
            }
            if replies.is_empty() { "Message posted on Swarm board.".into() } else { replies.join("\n\n") }
        }
        "kill" => {
            let name = payload["name"].as_str().unwrap_or_default();
            let res = hub.swarm.lock().unwrap_or_else(|e| e.into_inner()).kill_member(name);
            match res {
                Ok(()) => {
                    emit_orchestrate_snapshot(&app, Some(format!("Killed worker @{name}.")), None);
                    format!("Killed worker @{name}.")
                }
                Err(err) => {
                    emit_orchestrate_snapshot(&app, None, Some(err.clone()));
                    err
                }
            }
        }
        "clear" => {
            hub.swarm.lock().unwrap_or_else(|e| e.into_inner()).clear();
            emit_orchestrate_snapshot(&app, Some("Swarm board cleared.".into()), None);
            "Swarm board cleared.".into()
        }
        _ => {
            let snap = hub.swarm.lock().unwrap_or_else(|e| e.into_inner()).snapshot();
            emit_orchestrate_snapshot(&app, None, None);
            json!(snap).to_string()
        }
    }
}

async fn wake_swarm_worker(app: &AppHandle, name: &str, trigger: &str) -> String {
    let hub = OrchestrationHub::global();
    let member = {
        let mut board = hub.swarm.lock().unwrap_or_else(|e| e.into_inner());
        let Some(m) = board.live_member(name) else {
            return format!("No live worker named @{name}.");
        };
        board.set_state(name, "working");
        m
    };
    emit_orchestrate_snapshot(app, Some(format!("@{} is working...", member.name)), None);
    let history: String = {
        let board = hub.swarm.lock().unwrap_or_else(|e| e.into_inner());
        board.snapshot().messages.iter().rev().take(8).rev()
            .map(|m| format!("[{}]: {}", m.from, m.body))
            .collect::<Vec<_>>()
            .join("\n")
    };
    let prompt = format!("Swarm worker @{name} (role: {}).\nBrief: {}\n\nRecent board:\n{history}\n\nRespond to: {trigger}", member.role, member.brief);
    let paths = app.state::<AppState>().paths.clone();
    let reply = match call_worker_llm(&paths, &member.role, &prompt, &member.model).await {
        Ok((text, _)) => text,
        Err(err) => format!("Error: {err}"),
    };
    {
        let mut board = hub.swarm.lock().unwrap_or_else(|e| e.into_inner());
        board.set_state(name, "waiting");
        board.post(name, &reply);
    }
    emit_orchestrate_snapshot(app, Some(format!("@{} replied on board.", member.name)), None);
    reply
}
