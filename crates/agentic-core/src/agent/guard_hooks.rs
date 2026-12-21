use std::time::{Duration, Instant};

use super::observation::push_observation;
use super::ports::{ActionExecutor, AgentUi, LlmPort};
use super::runtime::AgentRuntime;
use super::status::set_status;
use crate::guard::{FailureKind, RetryDecision};
use crate::safety::{append_injection_warning, injection_log, unfence};
use crate::ui_text::{
    self, GUARD_PAUSE_LOG, GUARD_RETRY_LOG, PAUSED_BLOCKED_STATUS, PAUSED_RETRY_BUDGET_STATUS,
};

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
                let kind_text = format!("{kind:?}");
                self.ui.log(&ui_text::render(
                    GUARD_RETRY_LOG,
                    &[
                        ("attempt", &attempt.to_string()),
                        ("action_key", action_key),
                        ("kind", &kind_text),
                        ("backoff_ms", &backoff_ms.to_string()),
                        ("remaining_run", &remaining_run.to_string()),
                    ],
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
                self.ui.log(&ui_text::render(
                    GUARD_PAUSE_LOG,
                    &[("summary", &human_summary)],
                ));
                self.settle_skills(false);
                push_observation(&mut self.state, format!("The run paused: {human_summary}"));
                let blocked = matches!(kind, FailureKind::AuthRequired | FailureKind::Blocked);
                self.pause_run(if blocked {
                    PAUSED_BLOCKED_STATUS
                } else {
                    PAUSED_RETRY_BUDGET_STATUS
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
