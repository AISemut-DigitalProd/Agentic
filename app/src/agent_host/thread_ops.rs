use agentic_core::memory::{StateDb, honcho_store_message, load_honcho_config};
use agentic_core::profiles::multi_bot::default_multi_bot_dir;
use agentic_core::threads::{Journal, ThreadStore, ThreadSummary};
use agentic_core::todo::TodoSnapshot;
use agentic_core::ui_text::{SWITCH_WHILE_RUNNING, THREAD_NOT_FOUND};
use tauri::{AppHandle, Manager};

use super::AgentHost;
use super::panel_ui::emit_log;
use super::profile_session;
use super::session::save_thread;
use super::title_flow::upgrade_active_title;
use crate::state::AppState;

pub const RECENT_PROMPT_LIMIT: usize = 5;
pub const DELETE_WHILE_RUNNING: &str =
    "Stop the agent before deleting the active conversation.";
pub const DELETE_FAILED: &str = "Failed to delete conversation. It may already be deleted.";

pub fn thread_store(app: &AppHandle) -> ThreadStore {
    ThreadStore::at(app.state::<AppState>().paths.threads_dir())
}

pub fn prompt_journal(app: &AppHandle) -> Journal {
    Journal::at(app.state::<AppState>().paths.prompt_history_file())
}

pub fn chat_journal(app: &AppHandle) -> Journal {
    Journal::at(app.state::<AppState>().paths.chat_log_file())
}

pub fn thread_summaries(app: &AppHandle) -> Vec<ThreadSummary> {
    thread_store(app).summaries()
}

pub fn recent_prompts(app: &AppHandle) -> Vec<String> {
    let paths = &app.state::<AppState>().paths;
    let project_markers = collect_project_markers(paths);
    let project_prompts = collect_project_thread_prompts(app, &project_markers);
    let raw = prompt_journal(app).recent_texts(60);
    let mut seen = std::collections::HashSet::new();
    let mut unique_newest = Vec::new();
    for text in raw.into_iter().rev() {
        let trimmed = text.trim();
        let key = trimmed.to_lowercase();
        if key.is_empty()
            || matches_project_marker(trimmed, &project_markers)
            || project_prompts.contains(&key)
            || !seen.insert(key)
        {
            continue;
        }
        unique_newest.push(trimmed.to_string());
        if unique_newest.len() >= RECENT_PROMPT_LIMIT {
            break;
        }
    }
    unique_newest.reverse();
    unique_newest
}

fn compact_alnum(text: &str) -> String {
    text.chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .flat_map(char::to_lowercase)
        .collect()
}

fn collect_project_markers(paths: &agentic_core::settings::AppPaths) -> Vec<String> {
    let mut markers = Vec::new();
    for proj in super::ops_extras::ops_ide_projects::project_store(paths).list() {
        let lower_path = proj.path.trim().to_lowercase();
        if !lower_path.is_empty() {
            markers.push(lower_path);
        }
        let compact_name = compact_alnum(&proj.name);
        if compact_name.len() >= 4 {
            markers.push(compact_name);
        }
        if let Some(folder) = std::path::Path::new(&proj.path)
            .file_name()
            .and_then(|s| s.to_str())
        {
            let compact_dir = compact_alnum(folder);
            if compact_dir.len() >= 4 && !markers.contains(&compact_dir) {
                markers.push(compact_dir);
            }
        }
    }
    markers
}

fn matches_project_marker(text: &str, markers: &[String]) -> bool {
    if markers.is_empty() {
        return false;
    }
    let lower = text.to_lowercase();
    let compact = compact_alnum(text);
    markers.iter().any(|m| {
        if m.contains('/') || m.contains('\\') {
            lower.contains(m)
        } else {
            compact.contains(m)
        }
    })
}

fn collect_project_thread_prompts(
    app: &AppHandle,
    markers: &[String],
) -> std::collections::HashSet<String> {
    let mut excluded = std::collections::HashSet::new();
    if markers.is_empty() {
        return excluded;
    }
    let store = thread_store(app);
    for summary in store.summaries() {
        let Some(thread) = store.load(&summary.id) else {
            continue;
        };
        let mut is_project = matches_project_marker(&thread.title, markers);
        if !is_project {
            is_project = thread.logs.iter().any(|l| matches_project_marker(l, markers))
                || thread.messages.iter().any(|m| {
                    m["content"]
                        .as_str()
                        .is_some_and(|c| matches_project_marker(c, markers))
                });
        }
        if !is_project {
            continue;
        }
        for line in &thread.logs {
            if let Some(p) = line.strip_prefix("▶ ").map(str::trim)
                && !p.is_empty()
            {
                excluded.insert(p.to_lowercase());
            }
        }
        for msg in &thread.messages {
            if msg["role"].as_str() == Some("user")
                && let Some(c) = msg["content"].as_str().map(str::trim)
                && !c.is_empty()
            {
                let stripped = c.strip_prefix("Task: ").unwrap_or(c).trim();
                excluded.insert(stripped.to_lowercase());
            }
        }
    }
    excluded
}

pub fn persist_active_thread(app: &AppHandle) {
    let host = app.state::<AgentHost>();
    let conversation = host.runtime().as_ref().map(|rt| {
        (
            rt.thread_messages(),
            rt.outputs().to_vec(),
            rt.thread_todos(),
        )
    });
    let Some((messages, outputs, todos)) = conversation else {
        return;
    };
    let thread = host.session().snapshot(messages, outputs, todos);
    save_thread(&thread_store(app), thread);
}

pub fn persist_first_message(app: &AppHandle) {
    let host = app.state::<AgentHost>();
    if host.session().active_thread().is_some() {
        return;
    }
    persist_active_thread(app);
    if host.session().active_thread().is_some() {
        profile_session::begin(app);
    }
}

pub fn persist_when_stopped(app: &AppHandle) -> bool {
    let host = app.state::<AgentHost>();
    let running = host.runtime().as_ref().is_some_and(|rt| rt.state.running);
    let stopped = host.session().running_stopped(running);
    if stopped {
        persist_active_thread(app);
        upgrade_active_title(app);
        index_latest_chat_turn(app);
    }
    stopped
}

fn index_latest_chat_turn(app: &AppHandle) {
    let paths = app.state::<AppState>().paths.clone();
    let msgs = app
        .state::<AgentHost>()
        .runtime()
        .as_ref()
        .map(|rt| rt.thread_messages())
        .unwrap_or_default();
    let last_user = msgs.iter().rev().find(|m| m["role"].as_str() == Some("user"))
        .and_then(|m| m["content"].as_str()).unwrap_or_default();
    let last_asst = msgs.iter().rev().find(|m| m["role"].as_str() == Some("assistant"))
        .and_then(|m| m["content"].as_str()).unwrap_or_default();
    if last_user.is_empty() && last_asst.is_empty() { return; }
    let summary = format!("User: {}\nAssistant: {}", last_user.chars().take(400).collect::<String>(), last_asst.chars().take(800).collect::<String>());
    let root = default_multi_bot_dir(&paths.data_dir);
    let title: String = last_user.chars().take(60).collect();
    let _ = StateDb::open(&root.join("state.db")).and_then(|db| db.insert("session", "mochi-main", &title, &summary, "chat"));
    let mut honcho = load_honcho_config(&root.join("honcho.json"));
    honcho.api_key = super::ops_extras::bot_daemon::read_hub_secret(&paths, "honcho:api_key", &honcho.api_key);
    if honcho.enabled && honcho.backend == "honcho" {
        tauri::async_runtime::spawn(async move { let _ = honcho_store_message(&honcho, "mochi-main", &summary).await; });
    }
}

pub fn start_new_thread(app: &AppHandle) {
    persist_active_thread(app);
    let host = app.state::<AgentHost>();
    if host.session().active_thread().is_some() {
        profile_session::end(app);
    }
    if let Some(runtime) = host.runtime().as_mut() {
        runtime.reset_conversation();
    }
    host.session().start_fresh();
}

pub fn load_thread(app: &AppHandle, id: &str) {
    let host = app.state::<AgentHost>();
    if host.runtime().as_ref().is_some_and(|rt| rt.state.running) {
        emit_log(app, SWITCH_WHILE_RUNNING);
        return;
    }
    let Some(thread) = thread_store(app).load(id) else {
        emit_log(app, THREAD_NOT_FOUND);
        return;
    };
    persist_active_thread(app);
    if let Some(runtime) = host.runtime().as_mut() {
        runtime.restore_conversation(thread.messages.clone(), thread.outputs.clone());
        runtime.restore_todos(TodoSnapshot {
            todos: thread.todos.clone(),
            revision: thread.todo_revision,
        });
    }
    let mut adopted = thread;
    if adopted.logs.is_empty() && !adopted.messages.is_empty() {
        for turn in agentic_core::threads::conversation_turns(&adopted.messages) {
            let Some(text) = turn["content"].as_str().map(str::trim).filter(|s| !s.is_empty()) else {
                continue;
            };
            let line = match turn["role"].as_str() {
                Some("user") => format!("▶ {}", text.strip_prefix("Task: ").unwrap_or(text)),
                Some("assistant") => format!("✅ {text}"),
                _ => continue,
            };
            adopted.logs.push(line);
        }
    }
    host.session().adopt(&adopted);
}

pub fn delete_thread(app: &AppHandle, id: &str) -> Result<(), &'static str> {
    let host = app.state::<AgentHost>();
    let active = host.session().active_thread().as_deref() == Some(id);
    if active && host.runtime().as_ref().is_some_and(|rt| rt.state.running) {
        return Err(DELETE_WHILE_RUNNING);
    }
    thread_store(app).delete(id).map_err(|_| DELETE_FAILED)?;
    if active {
        profile_session::end(app);
        if let Some(runtime) = host.runtime().as_mut() {
            runtime.reset_conversation();
        }
        host.session().start_fresh();
    }
    Ok(())
}
