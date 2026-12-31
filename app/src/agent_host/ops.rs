use std::time::Instant;

use serde_json::Value;
use tauri::{AppHandle, Webview};

use super::hydrate::send_hydrate;
use super::ops_chat::{chat, save_session_skill};
use super::ops_runtime::{set_layout, sync_running, with_runtime};
use super::stop_request::request_stop;
use super::{
    ops_accounts, ops_bookmarks, ops_cli_agents, ops_curator, ops_doctor, ops_egress, ops_estop,
    ops_gateway, ops_goals, ops_llm, ops_mcp, ops_mcp_import, ops_memory, ops_pages, ops_panel,
    ops_parental, ops_profiles, ops_recorder, ops_replay, ops_rollback, ops_schedules,
    ops_site_notes, ops_skills, ops_trajectory, ops_update, ops_user_profile, ops_voice, ops_watch,
};
use crate::window::shell_guard::is_shell;

#[tauri::command]
pub async fn agent_op(app: AppHandle, webview: Webview, payload: Value) {
    if !is_shell(&webview) {
        return;
    }
    let _ = tauri::async_runtime::spawn_blocking(move || handle_op(app, payload)).await;
}

fn handle_op(app: AppHandle, payload: Value) {
    match payload["op"].as_str().unwrap_or_default() {
        "agentChat" => chat(&app, &payload),
        "agentSaveSessionSkill" => save_session_skill(&app),
        "agentStop" => {
            if !request_stop(&app) {
                return;
            }
        }
        "agentAllow" => with_runtime(&app, |rt| rt.allow_pending(false, Instant::now())),
        "agentAlways" => with_runtime(&app, |rt| rt.allow_pending(true, Instant::now())),
        "agentDeny" => with_runtime(&app, |rt| rt.deny_pending(Instant::now())),
        "agentCompact" => with_runtime(&app, |rt| {
            rt.compact_now();
        }),
        "agentPauseToggle" => with_runtime(&app, |rt| rt.toggle_pause(Instant::now())),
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
                || ops_curator::handle(&app, op, &payload)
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
