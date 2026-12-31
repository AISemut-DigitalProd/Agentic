use std::mem;
use std::path::Path;
use std::time::Instant;

use super::ports::{ActionExecutor, AgentUi, LlmPort};
use super::resume_fence::fence_resumed_history;
use super::runtime::{AgentRuntime, RUNNING_STATUS};
use super::state::AgentState;
use super::status::set_status;
use crate::checkpoint::{RunCheckpoint, RunStore, close_dangling_tool_calls, unix_seconds};
use crate::diagnostics::{log_ai_error, path_error};
use crate::ui_text::render;
pub use crate::ui_text::{NOTHING_TO_RESUME_LOG, RESUMED_TASK_LOG, RESUMING_LOG};
pub const RUN_SAVE_STAGE: &str = "agent.run_checkpoint";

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
        if let Err(error) = store.save(path, &checkpoint) {
            log_ai_error(RUN_SAVE_STAGE, &path_error(path, &error));
        }
    }

    pub fn resume_latest_run(&mut self, now: Instant) -> bool {
        match self.runs.as_ref().and_then(RunStore::latest_unfinished) {
            Some(path) => self.resume_run_file(&path, now),
            None => {
                self.ui.log(NOTHING_TO_RESUME_LOG);
                false
            }
        }
    }

    pub fn resume_run_file(&mut self, path: &Path, now: Instant) -> bool {
        let owned = self.runs.as_ref().is_some_and(|store| store.owns(path));
        let Some(checkpoint) = owned.then(|| RunStore::load(path)).flatten() else {
            self.ui.log(NOTHING_TO_RESUME_LOG);
            return false;
        };
        let mut messages = checkpoint.messages;
        fence_resumed_history(&mut messages);
        close_dangling_tool_calls(&mut messages, checkpoint.pending.is_some());
        self.state = AgentState {
            max_steps: self.state.max_steps,
            todos: mem::take(&mut self.state.todos),
            messages,
            task: checkpoint.task,
            step: checkpoint.step,
            run_file: Some(path.to_path_buf()),
            running: true,
            pending_at: Some(now),
            ..AgentState::default()
        };
        self.ui
            .log(&render(RESUMED_TASK_LOG, &[("task", &self.state.task)]));
        self.ui.log(RESUMING_LOG);
        set_status(&mut self.state, &self.ui, RUNNING_STATUS);
        true
    }
}
