use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::Sender;
use std::time::Instant;

use agentic_core::agent::{CompletionEvent, NO_SESSION_FOR_SKILL};
use agentic_core::context_files::compose_context;
use agentic_core::settings::{load_settings, preferred_model_labels};
use agentic_core::ui_text::{MODELS_LOADING, SINGLE_MODEL_HINT};

use serde_json::Value;
use tauri::{AppHandle, Manager, Webview};

use super::hydrate::send_hydrate;
use super::mentions::{collect_live_context, plan_mentions};
use super::ops_runtime::{set_layout, sync_running, with_runtime};
use super::panel_ui::{emit_log, emit_setup_blocked};
use super::refs_flow::{defer_for_references, join_context, references_context};
use super::side_questions::handle_chat as handle_side_question;
use super::stop_request::request_stop;
use super::thread_ops::{chat_journal, prompt_journal};
use super::{
    AgentHost, HostRuntime, ops_accounts, ops_bookmarks, ops_cli_agents, ops_doctor, ops_egress,
    ops_estop, ops_gateway, ops_goals, ops_llm, ops_mcp, ops_mcp_import, ops_memory, ops_pages,
    ops_panel, ops_parental, ops_profiles, ops_recorder, ops_replay, ops_rollback, ops_schedules,
    ops_site_notes, ops_skills, ops_trajectory, ops_update, ops_user_profile, ops_voice, ops_watch,
};
use crate::state::AppState;
use crate::tabs::pin_agent_to_active;
use crate::window::shell_guard::is_shell;

const NO_EXTRA_CONTEXT: &str = "";
static SINGLE_MODEL_HINT_SHOWN: AtomicBool = AtomicBool::new(false);

#[tauri::command]
pub async fn agent_op(app: AppHandle, webview: Webview, payload: Value) {
    if !is_shell(&webview) {
        return;
    }
    let _ = tauri::async_runtime::spawn_blocking(move || handle_op(app, payload)).await;
}

fn handle_op(app: AppHandle, payload: Value) {
    match payload["op"].as_str().unwrap_or_default() {
        "agentChat" => {
            chat(&app, &payload);
            super::thread_ops::persist_active_thread(&app);
        }
        "agentSaveSessionSkill" => save_session_skill(&app),
        "agentStop" => {
            if !request_stop(&app) { return; }
            super::thread_ops::persist_active_thread(&app);
        }
        "agentAllow" => with_runtime(&app, |rt| rt.allow_pending(false, Instant::now())),
        "agentAlways" => with_runtime(&app, |rt| rt.allow_pending(true, Instant::now())),
        "agentDeny" => with_runtime(&app, |rt| rt.deny_pending(Instant::now())),
        "agentPauseToggle" => with_runtime(&app, |rt| {
            if !rt.state.running {
                apply_selected_model(&app, rt, &payload);
            }
            rt.toggle_pause(Instant::now());
        }),
        "agentSetModel" => with_runtime(&app, |rt| {
            apply_selected_model(&app, rt, &payload);
        }),
        "agentDeleteOutput" => {
            let id = payload["id"].as_str().unwrap_or_default().to_string();
            with_runtime(&app, |rt| rt.delete_output(&id));
        }
        "agentLayout" => set_layout(&app, payload["mode"].as_str().unwrap_or_default()),
        op => {
            let _ = ops_panel::handle(&app, op, &payload)
                || ops_memory::handle(&app, op, &payload)
                || ops_pages::handle(&app, op, &payload)
                || ops_bookmarks::handle(&app, op, &payload)
                || ops_egress::handle(&app, op, &payload)
                || ops_estop::handle(&app, op, &payload)
                || ops_goals::handle(&app, op, &payload)
                || ops_gateway::handle(&app, op, &payload)
                || ops_llm::handle(&app, op, &payload)
                || ops_schedules::handle(&app, op, &payload)
                || ops_watch::handle(&app, op, &payload)
                || ops_mcp::handle(&app, op, &payload)
                || ops_profiles::handle(&app, op, &payload)
                || ops_rollback::handle(&app, op, &payload)
                || ops_replay::handle(&app, op, &payload)
                || ops_recorder::handle(&app, op, &payload)
                || ops_trajectory::handle(&app, op, &payload)
                || ops_cli_agents::handle(&app, op, &payload)
                || ops_doctor::handle(&app, op, &payload)
                || ops_update::handle(&app, op, &payload)
                || ops_voice::handle(&app, op)
                || ops_mcp_import::handle(&app, op, &payload)
                || ops_user_profile::handle(&app, op, &payload)
                || ops_accounts::handle(&app, op, &payload)
                || ops_site_notes::handle(&app, op, &payload)
                || ops_parental::handle(&app, op, &payload)
                || ops_skills::handle(&app, op, &payload);
        }
    }
    sync_running(&app);
    send_hydrate(&app);
}

pub(super) fn resume_chat(app: &AppHandle, payload: &Value) {
    chat(app, payload);
    sync_running(app);
    send_hydrate(app);
}

fn chat(app: &AppHandle, payload: &Value) {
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
        if runtime.awaits_reply() {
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

fn save_session_skill(app: &AppHandle) {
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

fn apply_selected_model(app: &AppHandle, runtime: &mut HostRuntime, payload: &Value) -> bool {
    let settings = load_settings(&app.state::<AppState>().paths);
    runtime.apply_settings(&settings);
    let chosen = payload["model"].as_str().unwrap_or_default().trim();
    let preferred = if chosen.is_empty() {
        preferred_model_labels(&settings)
    } else {
        vec![chosen.to_string()]
    };
    runtime.llm().bridge().set_preferred_models(preferred);
    runtime.state.preferred_model = (!chosen.is_empty()).then(|| chosen.to_string());
    if !chosen.is_empty() {
        runtime.state.bad_models.retain(|m| m != chosen);
    }
    settings.models.len() == 1
}

fn prepare_run(app: &AppHandle, runtime: &mut HostRuntime, payload: &Value) -> bool {
    let lone_model = apply_selected_model(app, runtime, payload);
    runtime.attach_image(payload["image"].as_str().unwrap_or_default());
    lone_model
}

fn record_prompt(app: &AppHandle, text: &str) {
    let text = text.trim();
    if text.is_empty() {
        return;
    }
    let is_ide = app.state::<AppState>().panel_mode() == crate::window::layout::PanelMode::Ide;
    if !is_ide {
        prompt_journal(app).append_text(text);
    }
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
    let ide_ws = super::ops_extras::ops_ide::resolve_workspace(paths);
    runtime.set_workspace_dir(ide_ws.clone());
    let mut extra = compose_context(
        &ide_ws,
        &paths.config_dir,
        &join_context(&plan.system_extra, references_context(payload)),
    );
    let tree_preview: Vec<String> = agentic_core::ide::list_tree(&ide_ws, 40)
        .into_iter()
        .map(|n| if n.is_dir { format!("{}/", n.path) } else { n.path })
        .collect();
    let tree_line = if tree_preview.is_empty() {
        "(empty folder)".to_string()
    } else {
        tree_preview.join(", ")
    };
    extra.push_str(&format!(
        "\n\n=== ACTIVE IDE WORKSPACE ===\n- Project folder: {}\n- Files (first 40): {tree_line}\n- Save all project code with `write_file`/`patch_file`/`apply_multi_patch` directly inside this folder (relative paths).\n- If the user requests React/Vite/Next/Vue/Node/Python/Rust, create a REAL multi-file project (never a single `*-react.html` shortcut).",
        ide_ws.display()
    ));
    if super::ops_extras::ops_pilot::is_pilot_active() {
        extra.push_str(&super::ops_extras::ops_pilot::pilot_prompt());
    }
    runtime.chat(&extra, &plan.task, Instant::now());
    let Some(sender) = completions.filter(|_| runtime.state.running) else {
        return;
    };
    runtime.state.collecting = plan.tabs.len() as u32;
    collect_live_context(app, &plan.tabs, sender);
}
