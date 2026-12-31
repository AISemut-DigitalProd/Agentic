use std::path::Path;
use std::time::Instant;

use serde_json::json;

use super::ports::{ActionExecutor, AgentUi, LlmPort};
use super::runtime::AgentRuntime;

const USER_ROLE: &str = "user";

impl<E: ActionExecutor, L: LlmPort, U: AgentUi> AgentRuntime<E, L, U> {
    pub fn resume_run_with_task(&mut self, path: &Path, task: &str, now: Instant) -> bool {
        self.continue_run_with_task(path, task, now, false)
    }

    pub fn fork_run_with_task(&mut self, path: &Path, task: &str, now: Instant) -> bool {
        self.continue_run_with_task(path, task, now, true)
    }

    fn continue_run_with_task(
        &mut self,
        path: &Path,
        task: &str,
        now: Instant,
        fork: bool,
    ) -> bool {
        if !self.resume_run_file(path, now) {
            return false;
        }
        if fork {
            self.new_run_file();
        }
        self.state.task = task.to_string();
        self.state.step = 0;
        self.state
            .messages
            .push(json!({"role": USER_ROLE, "content": task}));
        self.apply_session_start_hooks();
        true
    }
}
