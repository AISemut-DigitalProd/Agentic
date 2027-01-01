use std::collections::VecDeque;
use std::time::{SystemTime, UNIX_EPOCH};

use agentic_core::output::AgentOutput;
use agentic_core::replay::resume_instruction;
use agentic_core::threads::{AgentThread, ThreadStore, ThreadTokens};
use agentic_core::title::{TitleSource, derive_title};
use agentic_core::todo::TodoSnapshot;
use serde_json::Value;

const LOG_BUFFER_LIMIT: usize = 2000;
const THREAD_TITLE_LIMIT: usize = 60;
const THREAD_ID_PREFIX: &str = "t";
const UNTITLED_THREAD: &str = "Untitled";

#[derive(Default)]
pub struct PanelSession {
    logs: VecDeque<String>,
    active_thread: Option<String>,
    created_at: u64,
    force_reset: bool,
    was_running: bool,
    title_hint: Option<String>,
    tokens: ThreadTokens,
}

impl PanelSession {
    pub fn record_log(&mut self, line: &str) {
        if self.logs.len() >= LOG_BUFFER_LIMIT {
            self.logs.pop_front();
        }
        self.logs.push_back(line.to_string());
    }

    pub fn record_usage(&mut self, input: u64, output: u64, cache: u64) {
        self.tokens.add(input, output, cache);
    }

    pub fn tokens(&self) -> ThreadTokens {
        self.tokens
    }

    pub fn logs(&self) -> Vec<String> {
        self.logs.iter().cloned().collect()
    }

    pub fn active_thread(&self) -> Option<String> {
        self.active_thread.clone()
    }

    pub fn take_force_reset(&mut self) -> bool {
        std::mem::take(&mut self.force_reset)
    }

    pub fn running_stopped(&mut self, running: bool) -> bool {
        let stopped = self.was_running && !running;
        self.was_running = running;
        stopped
    }

    pub fn start_fresh(&mut self) {
        self.logs.clear();
        self.active_thread = None;
        self.created_at = 0;
        self.force_reset = true;
        self.title_hint = None;
        self.tokens = ThreadTokens::default();
    }

    pub fn set_title_hint(&mut self, title: Option<String>) {
        self.title_hint = title;
    }

    pub fn adopt(&mut self, thread: &AgentThread) {
        self.logs = thread.logs.iter().cloned().collect();
        self.active_thread = Some(thread.id.clone());
        self.created_at = thread.created_at;
        self.force_reset = true;
        self.title_hint = None;
        self.tokens = thread.tokens;
    }

    pub fn snapshot(
        &mut self,
        messages: Vec<Value>,
        outputs: Vec<AgentOutput>,
        todos: TodoSnapshot,
    ) -> Option<AgentThread> {
        if messages.is_empty() && outputs.is_empty() {
            return None;
        }
        let now = now_secs();
        let id = self
            .active_thread
            .get_or_insert_with(|| format!("{THREAD_ID_PREFIX}{}", now_millis()))
            .clone();
        if self.created_at == 0 {
            self.created_at = now;
        }
        Some(AgentThread {
            id,
            title: self
                .title_hint
                .clone()
                .unwrap_or_else(|| thread_title(&messages)),
            title_source: Some(TitleSource::Derived),
            created_at: self.created_at,
            updated_at: now,
            logs: self.logs(),
            outputs,
            messages,
            todos: todos.todos,
            todo_revision: todos.revision,
            tokens: self.tokens,
        })
    }
}

pub fn save_thread(store: &ThreadStore, thread: Option<AgentThread>) {
    if let Some(thread) = thread {
        store.save_keeping_better_title(&thread).ok();
    }
}

fn thread_title(messages: &[Value]) -> String {
    let first_user = messages
        .iter()
        .find(|message| message["role"] == "user")
        .and_then(|message| message["content"].as_str())
        .unwrap_or(UNTITLED_THREAD);
    let first_user = resume_instruction(first_user).unwrap_or(first_user);
    derive_title(first_user)
        .unwrap_or_else(|| first_user.chars().take(THREAD_TITLE_LIMIT).collect())
}

fn now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_secs())
}

fn now_millis() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_millis())
}
