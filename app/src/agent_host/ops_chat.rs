use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::Sender;
use std::time::Instant;

use agentic_core::agent::{CompletionEvent, NO_SESSION_FOR_SKILL};
use agentic_core::context_files::compose_context;
use agentic_core::project_trust::{ProjectGate, ProjectTrust};
use agentic_core::settings::{load_settings, preferred_model_labels};
use agentic_core::ui_text::{MODELS_LOADING, SINGLE_MODEL_HINT};
use serde_json::Value;
use tauri::{AppHandle, Manager};

use super::mentions::{collect_live_context, plan_mentions};
use super::panel_ui::{emit_log, emit_setup_blocked};
use super::refs_flow::{defer_for_references, join_context, references_context};
use super::side_questions::handle_chat as handle_side_question;
use super::thread_ops::{chat_journal, prompt_journal};
use super::{AgentHost, HostRuntime};
use crate::state::AppState;
use crate::tabs::pin_agent_to_active;

const NO_EXTRA_CONTEXT: &str = "";
static SINGLE_MODEL_HINT_SHOWN: AtomicBool = AtomicBool::new(false);

pub(super) fn chat(app: &AppHandle, payload: &Value) {
    let text = payload["text"].as_str().unwrap_or_default();
    if handle_side_question(app, text) {
        return;
    }
    if defer_for_references(app, payload) {
        return;
    }
    record_prompt(app, text);
    let host = app.state::<AgentHost>();
    let mut guard = host.runtime();
    if let Some(runtime) = guard.as_mut() {
        if !runtime.accepts_question_id(payload["questionId"].as_u64()) {
            return;
        }
        if runtime.awaits_reply() || runtime.state.running {
            runtime.chat(references_context(payload), text, Instant::now());
            return;
        }
        app.state::<AppState>().guards().clear();
        let lone_model = prepare_run(app, runtime, payload);
        pin_agent_to_active(app);
        start_with_mentions(app, runtime, host.completions(), payload);
        hint_single_model(app, lone_model);
        return;
    }
    drop(guard);
    let reason = host
        .setup_error()
        .unwrap_or_else(|| MODELS_LOADING.to_string());
    emit_setup_blocked(app, text, &reason);
}

pub(super) fn save_session_skill(app: &AppHandle) {
    let host = app.state::<AgentHost>();
    let mut guard = host.runtime();
    let Some(runtime) = guard.as_mut().filter(|rt| !rt.state.running) else {
        return;
    };
    let Some(task) = runtime.session_skill_task() else {
        emit_log(app, NO_SESSION_FOR_SKILL);
        return;
    };
    app.state::<AppState>().guards().clear();
    let lone_model = prepare_run(app, runtime, &Value::Null);
    pin_agent_to_active(app);
    runtime.chat(NO_EXTRA_CONTEXT, &task, Instant::now());
    hint_single_model(app, lone_model);
}

fn hint_single_model(app: &AppHandle, lone_model: bool) {
    if lone_model && !SINGLE_MODEL_HINT_SHOWN.swap(true, Ordering::Relaxed) {
        emit_log(app, SINGLE_MODEL_HINT);
    }
}

fn prepare_run(app: &AppHandle, runtime: &mut HostRuntime, payload: &Value) -> bool {
    let settings = load_settings(&app.state::<AppState>().paths);
    runtime.apply_settings(&settings);
    let chosen = payload["model"].as_str().unwrap_or_default();
    let preferred = if chosen.is_empty() {
        preferred_model_labels(&settings)
    } else {
        vec![chosen.to_string()]
    };
    runtime.llm().bridge().set_preferred_models(preferred);
    runtime.attach_image(payload["image"].as_str().unwrap_or_default());
    settings.models.len() == 1
}

fn record_prompt(app: &AppHandle, text: &str) {
    let text = text.trim();
    if text.is_empty() {
        return;
    }
    prompt_journal(app).append_text(text);
    chat_journal(app).append_text(text);
}

fn start_with_mentions(
    app: &AppHandle,
    runtime: &mut HostRuntime,
    completions: Option<Sender<CompletionEvent>>,
    payload: &Value,
) {
    let text = payload["text"].as_str().unwrap_or_default();
    let plan = plan_mentions(app, text);
    let paths = &app.state::<AppState>().paths;
    let gate = ProjectGate::resolve(&ProjectTrust::for_paths(paths), &paths.workspace_dir());
    let extra = compose_context(
        &gate,
        &paths.config_dir,
        &join_context(&plan.system_extra, references_context(payload)),
    );
    runtime.chat(&extra, &plan.task, Instant::now());
    let Some(sender) = completions.filter(|_| runtime.state.running) else {
        return;
    };
    runtime.state.collecting = plan.tabs.len() as u32;
    collect_live_context(app, &plan.tabs, sender);
}
