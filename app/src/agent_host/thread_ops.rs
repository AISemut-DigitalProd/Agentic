use agentic_core::threads::{Journal, ThreadStore, ThreadSummary};
use agentic_core::todo::TodoSnapshot;
use tauri::{AppHandle, Manager};

use super::AgentHost;
use super::panel_ui::emit_log;
use super::profile_session;
use super::session::save_thread;
use super::title_flow::upgrade_active_title;
use crate::state::AppState;

pub const RECENT_PROMPT_LIMIT: usize = 5;
const SWITCH_WHILE_RUNNING: &str = "Stop the running agent before switching threads.";
const THREAD_NOT_FOUND: &str = "That conversation could not be loaded.";
pub const DELETE_WHILE_RUNNING: &str =
    "Hentikan agen dulu sebelum menghapus percakapan yang sedang berjalan.";
pub const DELETE_FAILED: &str = "Percakapan gagal dihapus. Mungkin sudah terhapus.";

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
    prompt_journal(app).recent_texts(RECENT_PROMPT_LIMIT)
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
    }
    stopped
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
    host.session().adopt(&thread);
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
