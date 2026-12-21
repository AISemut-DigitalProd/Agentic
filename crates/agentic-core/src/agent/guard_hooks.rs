use std::time::{Duration, Instant};

use super::observation::push_observation;
use super::ports::{ActionExecutor, AgentUi, LlmPort};
use super::runtime::AgentRuntime;
use super::status::set_status;
use crate::guard::{FailureKind, RetryDecision};
use crate::safety::{append_injection_warning, injection_log, unfence};

const BLOCKED_STATUS: &str = "Paused (blocked)";
const BUDGET_STATUS: &str = "Paused (retry budget)";

impl<E: ActionExecutor, L: LlmPort, U: AgentUi> AgentRuntime<E, L, U> {
    pub(super) fn retry_failed(&mut self, action_key: &str, detail: &str, now: Instant) -> bool {
        self.note_tool_failure(action_key, detail);
        match self.state.retry_budget.record_attempt(action_key, detail) {
            RetryDecision::Retry {
                attempt,
                remaining_run,
                backoff_ms,
                kind,
                hint,
            } => {
                self.ui.log(&format!(
                    "↻ Retry {attempt} for {action_key} ({kind:?}) in {backoff_ms} ms — {remaining_run} left this run."
                ));
                push_observation(
                    &mut self.state,
                    format!("RECOVERY HINT after a failed {action_key} ({kind:?}): {hint}"),
                );
                self.state.pending_at = Some(now + Duration::from_millis(backoff_ms));
                true
            }
            RetryDecision::Stop {
                kind,
                human_summary,
            } => {
                self.ui.log(&format!("⏸ {human_summary}"));
                self.settle_skills(false);
                push_observation(&mut self.state, format!("The run paused: {human_summary}"));
                let blocked = matches!(kind, FailureKind::AuthRequired | FailureKind::Blocked);
                self.pause_run(if blocked {
                    BLOCKED_STATUS
                } else {
                    BUDGET_STATUS
                });
                false
            }
        }
    }

    pub(super) fn pause_run(&mut self, status: &str) {
        self.state.running = false;
        self.state.paused = true;
        self.state.pending_at = None;
        set_status(&mut self.state, &self.ui, status);
    }
}

impl<E: ActionExecutor, L: LlmPort, U: AgentUi> AgentRuntime<E, L, U> {
    pub(super) fn flag_injection(&self, text: &mut String) {
        let scanned = unfence(text);
        let signals = append_injection_warning(text, &scanned);
        if !signals.is_empty() {
            self.ui.log(&injection_log(&signals));
        }
    }
}
