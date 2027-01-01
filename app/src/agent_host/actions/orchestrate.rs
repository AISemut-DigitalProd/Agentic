use std::sync::Arc;
use std::time::Instant;

use agentic_core::agent::{ActionOutcome, Observation};
use agentic_core::llm::{
    CONNECT_TIMEOUT, ChatRequest, LlmClient, SwitchMode, configured_models, resolve_models,
};
use agentic_core::orchestration::{
    ExecFuture, OrchestrationHub, SubagentRunRecord, WorkflowExecutor, WorkflowSpec,
    execute_workflow,
};
use agentic_core::settings::{AppPaths, load_settings};
use serde_json::{Value, json};
use tauri::{AppHandle, Manager};
use tokio::sync::Semaphore;
use tokio::task::JoinSet;

use super::completion::send_when_ready;
use crate::agent_host::PageExecutor;
use crate::agent_host::panel_ui::emit;
use crate::state::AppState;

pub struct AppLlmExecutor {
    pub paths: AppPaths,
}

impl WorkflowExecutor for AppLlmExecutor {
    fn run_task(&self, role: String, prompt: String, preferred_model: String) -> ExecFuture {
        let paths = self.paths.clone();
        Box::pin(async move { call_worker_llm(&paths, &role, &prompt, &preferred_model).await })
    }
}

pub async fn call_worker_llm(
    paths: &AppPaths,
    role: &str,
    prompt: &str,
    preferred_model: &str,
) -> Result<(String, String), String> {
    let settings = load_settings(paths);
    let mut configured = configured_models(settings.models.clone()).map_err(str::to_string)?;
    let http = reqwest::Client::builder().connect_timeout(CONNECT_TIMEOUT).build().unwrap_or_default();
    configured = resolve_models(&http, configured).await;
    if configured.is_empty() {
        return Err("No configured LLM model. Add a provider in Settings.".into());
    }
    let pref = preferred_model.trim();
    if !pref.is_empty() {
        if let Some(pos) = configured.iter().position(|m| {
            m.display_label().eq_ignore_ascii_case(pref) || m.model.eq_ignore_ascii_case(pref)
        }) {
            let picked = configured.remove(pos);
            configured.insert(0, picked);
        }
    }
    let used_model = configured[0].display_label().to_string();
    let sys = format!("You are a focused specialist subagent with role '{role}'. Deliver concise, actionable, verified findings.");
    let req = ChatRequest {
        models: configured,
        priority_count: 1,
        mode: SwitchMode::parse(&settings.ai_switch_mode),
        messages: vec![
            json!({ "role": "system", "content": sys }),
            json!({ "role": "user", "content": prompt }),
        ],
        tools: Vec::new(),
        auxiliary_label: settings.auxiliary_model.clone(),
        global_effort: None,
    };
    let reply = LlmClient::new(http).chat(req).await?;
    Ok((reply.content, used_model))
}

pub fn emit_orchestrate_snapshot(app: &AppHandle, notice: Option<String>, error: Option<String>) {
    let hub = OrchestrationHub::global();
    let swarm = hub.swarm.lock().unwrap_or_else(|e| e.into_inner()).snapshot();
    let subagents = hub.subagents.lock().unwrap_or_else(|e| e.into_inner()).clone();
    let workflows = hub.workflows.lock().unwrap_or_else(|e| e.into_inner()).clone();
    let settings = load_settings(&app.state::<AppState>().paths);
    let models: Vec<String> = settings.models.iter().map(|m| m.display_label().to_string()).collect();
    emit(app, "orchestrateRender", json!({
        "swarm": swarm, "subagents": subagents, "workflows": workflows,
        "models": models, "notice": notice, "error": error,
    }));
}

pub async fn run_parallel_batch(
    app: AppHandle,
    tasks: Vec<(String, String, String, String)>,
    max_conc: usize,
) -> String {
    let hub = OrchestrationHub::global().clone();
    let paths = app.state::<AppState>().paths.clone();
    let gate = Arc::new(Semaphore::new(max_conc.clamp(1, 4)));
    let mut set = JoinSet::new();
    for (idx, (role, goal, ctx, model)) in tasks.into_iter().enumerate() {
        let id = hub.next_id("sub");
        hub.upsert_subagent(SubagentRunRecord {
            id: id.clone(), role: role.clone(), goal: goal.clone(), model: model.clone(),
            state: "running".into(), worktree: String::new(), output: String::new(), duration_ms: 0,
        });
        let sem = Arc::clone(&gate);
        let p = paths.clone();
        let h = Arc::clone(&hub);
        let a = app.clone();
        set.spawn(async move {
            let t0 = Instant::now();
            let _permit = sem.acquire_owned().await.ok();
            let full_prompt = if ctx.trim().is_empty() { goal.clone() } else { format!("{goal}\n\nContext:\n{ctx}") };
            let res = call_worker_llm(&p, &role, &full_prompt, &model).await;
            let (state, out, used) = match res {
                Ok((text, m)) => ("done".to_string(), text, m),
                Err(err) => ("error".to_string(), err, model),
            };
            h.upsert_subagent(SubagentRunRecord {
                id: id.clone(), role: role.clone(), goal, model: used.clone(),
                state: state.clone(), worktree: String::new(), output: out.clone(),
                duration_ms: t0.elapsed().as_millis() as u64,
            });
            emit_orchestrate_snapshot(&a, None, None);
            (idx, format!("[{id} | {role} | {used} | {state}]\n{out}"))
        });
    }
    emit_orchestrate_snapshot(&app, Some("Parallel subagents launched.".into()), None);
    let mut rows = Vec::new();
    while let Some(Ok(item)) = set.join_next().await {
        rows.push(item);
    }
    rows.sort_by_key(|(i, _)| *i);
    emit_orchestrate_snapshot(&app, Some("Parallel subagents completed.".into()), None);
    rows.into_iter().map(|(_, s)| s).collect::<Vec<_>>().join("\n\n---\n\n")
}

pub fn parallel_subagents(executor: &PageExecutor, action: &Value) -> ActionOutcome {
    let tasks: Vec<(String, String, String, String)> = action["tasks"]
        .as_array()
        .map(|arr| {
            arr.iter()
                .filter_map(|t| {
                    let goal = t["goal"].as_str()?.trim().to_string();
                    if goal.is_empty() { return None; }
                    let role = t["role"].as_str().unwrap_or("worker").to_string();
                    let ctx = t["context"].as_str().unwrap_or_default().to_string();
                    let model = t["model"].as_str().unwrap_or_default().to_string();
                    Some((role, goal, ctx, model))
                })
                .collect()
        })
        .unwrap_or_default();
    if tasks.is_empty() {
        return ActionOutcome::Continue { observation: "parallel_subagents: tasks array is required.".into() };
    }
    let max_conc = action["max_concurrency"].as_u64().unwrap_or(3) as usize;
    let app = executor.app.clone();
    executor.log(&format!("parallel_subagents({} tasks, max={max_conc})", tasks.len()));
    send_when_ready(executor.completions.clone(), async move {
        let report = run_parallel_batch(app, tasks, max_conc).await;
        Observation::new(report, Instant::now())
    });
    ActionOutcome::Async
}

pub fn run_workflow_tool(executor: &PageExecutor, action: &Value) -> ActionOutcome {
    let Ok(spec) = serde_json::from_value::<WorkflowSpec>(action.clone()) else {
        return ActionOutcome::Continue { observation: "run_workflow: invalid workflow spec (needs name + phases).".into() };
    };
    let app = executor.app.clone();
    let paths = app.state::<AppState>().paths.clone();
    let wf_id = OrchestrationHub::global().next_id("wf");
    executor.log(&format!("run_workflow({}: {} phases)", spec.name, spec.phases.len()));
    send_when_ready(executor.completions.clone(), async move {
        let report = execute_workflow(wf_id, spec, Arc::new(AppLlmExecutor { paths })).await;
        let summary = format!("Workflow '{}' ({}ms, ok={}):\n{}", report.name, report.duration_ms, report.ok, report.final_output);
        OrchestrationHub::global().push_workflow(report);
        emit_orchestrate_snapshot(&app, Some("Workflow run completed.".into()), None);
        Observation::new(summary, Instant::now())
    });
    ActionOutcome::Async
}

pub fn swarm_tool(executor: &PageExecutor, action: &Value) -> ActionOutcome {
    let act = action["action"].as_str().unwrap_or("status");
    let app = executor.app.clone();
    let payload = action.clone();
    executor.log(&format!("swarm({act})"));
    send_when_ready(executor.completions.clone(), async move {
        let out = crate::agent_host::ops_extras::ops_orchestrate::apply_swarm_action(app, payload).await;
        Observation::new(out, Instant::now())
    });
    ActionOutcome::Async
}
