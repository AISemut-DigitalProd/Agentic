use std::sync::mpsc::Receiver;
use std::time::{Duration, Instant};

use serde_json::json;

use super::completion::CompletionEvent;
use super::ports::{ActionExecutor, AgentUi, LlmPort};
use super::state::AgentState;
use super::status::set_status;
use crate::approval::Approvals;

pub const TICK_INTERVAL: Duration = Duration::from_millis(500);
pub const STREAM_FLUSH_INTERVAL: Duration = Duration::from_millis(100);
pub const STALL_TICK_LIMIT: u32 = 20;

pub(super) const RUNNING_STATUS: &str = "Running";

pub struct AgentRuntime<E: ActionExecutor, L: LlmPort, U: AgentUi> {
    pub state: AgentState,
    pub(super) executor: E,
    pub(super) llm: L,
    pub(super) ui: U,
    pub(super) completions: Receiver<CompletionEvent>,
    pub(super) approvals: Approvals,
    pub(super) context_compress: bool,
    pub(super) base_prompt: String,
}

impl<E: ActionExecutor, L: LlmPort, U: AgentUi> AgentRuntime<E, L, U> {
    pub fn new(executor: E, llm: L, ui: U, completions: Receiver<CompletionEvent>) -> Self {
        Self {
            state: AgentState::default(),
            executor,
            llm,
            ui,
            completions,
            approvals: Approvals::default(),
            context_compress: true,
            base_prompt: String::new(),
        }
    }

    pub fn with_base_prompt(mut self, base_prompt: String) -> Self {
        self.base_prompt = base_prompt;
        self
    }

    pub fn with_context_compress(mut self, enabled: bool) -> Self {
        self.context_compress = enabled;
        self
    }

    pub fn with_approvals(mut self, approvals: Approvals) -> Self {
        self.approvals = approvals;
        self
    }

    pub fn approvals_mut(&mut self) -> &mut Approvals {
        &mut self.approvals
    }

    pub fn llm(&self) -> &L {
        &self.llm
    }

    pub fn start(&mut self, extra_context: &str, task: &str, now: Instant) {
        self.state = AgentState {
            max_steps: self.state.max_steps,
            messages: vec![json!({"role": "user", "content": task})],
            extra_system_context: extra_context.to_string(),
            running: true,
            pending_at: Some(now),
            ..AgentState::default()
        };
        self.refresh_system_prompt();
        set_status(&mut self.state, &self.ui, RUNNING_STATUS);
    }
}
