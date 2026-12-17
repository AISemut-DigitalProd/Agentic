use std::sync::mpsc::Sender;
use std::time::Instant;

use agentic_core::agent::CompletionEvent;

use serde_json::Value;
use tauri::{AppHandle, Manager};

use super::hydrate::send_hydrate;
use super::mentions::{collect_live_context, plan_mentions};
use super::panel_ui::emit_log;
use super::{AgentHost, HostRuntime};
use crate::state::AppState;
use crate::tabs::show_only_active;
use crate::window::layout::PanelMode;
use crate::window::{MAIN_WINDOW, apply_layout};

const MODELS_LOADING: &str = "AI models are still loading — try again in a moment.";
const FULL_MODE: &str = "full";
const NO_EXTRA_CONTEXT: &str = "";

#[tauri::command]
pub fn agent_op(app: AppHandle, payload: Value) {
    match payload["op"].as_str().unwrap_or_default() {
        "agentChat" => chat(&app, payload["text"].as_str().unwrap_or_default()),
        "agentStop" => with_runtime(&app, HostRuntime::stop),
        "agentAllow" => with_runtime(&app, |rt| rt.allow_pending(false, Instant::now())),
        "agentAlways" => with_runtime(&app, |rt| rt.allow_pending(true, Instant::now())),
        "agentDeny" => with_runtime(&app, |rt| rt.deny_pending(Instant::now())),
        "agentPauseToggle" => with_runtime(&app, |rt| rt.toggle_pause(Instant::now())),
        "agentDeleteOutput" => {
            let id = payload["id"].as_str().unwrap_or_default().to_string();
            with_runtime(&app, |rt| rt.delete_output(&id));
        }
        "agentLayout" => set_layout(&app, payload["mode"].as_str().unwrap_or_default()),
        _ => {}
    }
    sync_running(&app);
    send_hydrate(&app);
}

fn chat(app: &AppHandle, text: &str) {
    let host = app.state::<AgentHost>();
    let mut guard = host.runtime();
    if let Some(runtime) = guard.as_mut() {
        if runtime.state.question.is_some() {
            runtime.chat(NO_EXTRA_CONTEXT, text, Instant::now());
            return;
        }
        app.state::<AppState>().guards().clear();
        start_with_mentions(app, runtime, host.completions(), text);
        return;
    }
    drop(guard);
    let message = host
        .setup_error()
        .unwrap_or_else(|| MODELS_LOADING.to_string());
    emit_log(app, &message);
}

fn start_with_mentions(
    app: &AppHandle,
    runtime: &mut HostRuntime,
    completions: Option<Sender<CompletionEvent>>,
    text: &str,
) {
    let plan = plan_mentions(app, text);
    runtime.chat(&plan.system_extra, &plan.task, Instant::now());
    let Some(sender) = completions.filter(|_| runtime.state.running) else {
        return;
    };
    runtime.state.collecting = plan.tabs.len() as u32;
    collect_live_context(app, &plan.tabs, sender);
}

fn sync_running(app: &AppHandle) {
    let running = app
        .state::<AgentHost>()
        .runtime()
        .as_ref()
        .is_some_and(|rt| rt.state.running);
    app.state::<AppState>().set_agent_running(running);
}

fn with_runtime(app: &AppHandle, action: impl FnOnce(&mut HostRuntime)) {
    if let Some(runtime) = app.state::<AgentHost>().runtime().as_mut() {
        action(runtime);
    }
}

fn set_layout(app: &AppHandle, mode: &str) {
    let mode = if mode == FULL_MODE {
        PanelMode::Full
    } else {
        PanelMode::Side
    };
    app.state::<AppState>().set_panel_mode(mode);
    if let Some(window) = app.get_window(MAIN_WINDOW) {
        let _ = apply_layout(&window, mode);
    }
    let _ = show_only_active(app);
}
