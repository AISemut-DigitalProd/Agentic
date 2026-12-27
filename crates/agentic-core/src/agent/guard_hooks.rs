use std::time::{Duration, Instant};

use super::observation::push_observation;
use super::ports::{ActionExecutor, AgentUi, LlmPort};
use super::runtime::AgentRuntime;
use super::source_fallback::is_refused_research;
use super::status::set_status;
use crate::guard::{FailureKind, RetryDecision};
use crate::safety::{append_injection_warning, injection_log, unfence};
use crate::ui_text::{
    self, GUARD_PAUSE_LOG, GUARD_RETRY_LOG, PAUSED_BLOCKED_STATUS, RETRY_BUDGET_REASON,
    RETRY_BUDGET_STOP_STATUS,
};

impl<E: ActionExecutor, L: LlmPort, U: AgentUi> AgentRuntime<E, L, U> {
    pub(super) fn retry_failed(&mut self, action_key: &str, detail: &str, now: Instant) -> bool {
        self.note_tool_failure(action_key, detail);
        if is_refused_research(action_key, detail) {
            return self.skip_refused_source(action_key, detail);
        }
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
                if matches!(kind, FailureKind::AuthRequired | FailureKind::Blocked) {
                    self.pause_for_user(&human_summary);
                } else {
                    let reason =
                        ui_text::render(RETRY_BUDGET_REASON, &[("summary", &human_summary)]);
                    self.stop_hopeless(RETRY_BUDGET_STOP_STATUS, &reason);
                }
                false
            }
        }
    }

    fn pause_for_user(&mut self, summary: &str) {
        self.ui
            .log(&ui_text::render(GUARD_PAUSE_LOG, &[("summary", summary)]));
        self.settle_skills(false);
        push_observation(&mut self.state, format!("The run paused: {summary}"));
        self.pause_run(PAUSED_BLOCKED_STATUS);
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
