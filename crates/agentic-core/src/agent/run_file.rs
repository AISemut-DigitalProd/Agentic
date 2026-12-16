use std::time::Instant;

use super::ports::{ActionExecutor, AgentUi, LlmPort};
use super::runtime::{AgentRuntime, RUNNING_STATUS};
use super::state::AgentState;
use super::status::set_status;
use crate::checkpoint::{RunCheckpoint, RunStore, close_dangling_tool_calls, unix_seconds};

pub const RESUMING_LOG: &str = "↻ Resuming agent run";
pub const NOTHING_TO_RESUME_LOG: &str = "No agent task to resume.";

impl<E: ActionExecutor, L: LlmPort, U: AgentUi> AgentRuntime<E, L, U> {
    pub(super) fn new_run_file(&mut self) {
        self.state.run_file = self.runs.as_ref().map(RunStore::new_run_file);
    }

    pub(super) fn save_run(&self, done: bool) {
        let (Some(store), Some(path)) = (&self.runs, &self.state.run_file) else {
            return;
        };
        let checkpoint = RunCheckpoint {
            task: self.state.task.clone(),
            step: self.state.step,
            messages: self.state.messages.clone(),
            pending: self
                .state
                .pending_approval
                .as_ref()
                .map(|pending| pending.action.clone()),
            done,
            at: unix_seconds(),
        };
        let _ = store.save(path, &checkpoint);
    }

    pub fn resume_latest_run(&mut self, now: Instant) -> bool {
        let Some(path) = self.runs.as_ref().and_then(RunStore::latest_unfinished) else {
            self.ui.log(NOTHING_TO_RESUME_LOG);
            return false;
        };
        let Some(checkpoint) = RunStore::load(&path) else {
            self.ui.log(NOTHING_TO_RESUME_LOG);
            return false;
        };
        let mut messages = checkpoint.messages;
        close_dangling_tool_calls(&mut messages, checkpoint.pending.is_some());
        self.state = AgentState {
            max_steps: self.state.max_steps,
            messages,
            task: checkpoint.task,
            step: checkpoint.step,
            run_file: Some(path),
            running: true,
            pending_at: Some(now),
            ..AgentState::default()
        };
        self.ui.log(RESUMING_LOG);
        set_status(&mut self.state, &self.ui, RUNNING_STATUS);
        true
    }
}
