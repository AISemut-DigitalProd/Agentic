use std::time::{Duration, Instant};

use serde_json::{Value, json};

use super::observation::push_observation;
use super::ports::{ActionExecutor, AgentUi, LlmPort};
use super::runtime::AgentRuntime;
use super::status::set_status;
use crate::guard::{FailureKind, RetryDecision, StagnationVerdict};
use crate::safety::{append_injection_warning, injection_log, unfence};

pub const ANTI_LOOP_WARNING: &str = "ANTI-LOOP WARNING: Aksi yang sama tidak mengubah DOM/layar. WAJIB ganti strategi sekarang (mis. pakai inspect_visual lalu click_xy pada kanvas, shortcut keyboard, eval_js, atau ref lain).";
pub const MAX_FAILED_ACTIONS: usize = 8;
const STAGNANT_LOG: &str =
    "⚠ Stagnant action (DOM unchanged) — asking the agent to change strategy.";
const ANTI_LOOP_PAUSE_LOG: &str = "⏸ Anti-loop: the same action failed 3 times without a screen change — paused for confirmation (click Resume).";
const ANTI_LOOP_STATUS: &str = "Paused (anti-loop)";
const BLOCKED_STATUS: &str = "Paused (blocked)";
const BUDGET_STATUS: &str = "Paused (retry budget)";
const STAGNANT_DETAIL: &str = "DOM unchanged after a repeated identical action";
const NO_REF: &str = "no-ref";

impl<E: ActionExecutor, L: LlmPort, U: AgentUi> AgentRuntime<E, L, U> {
    pub(super) fn stagnation_allows(&mut self, name: &str, action: &Value, now: Instant) -> bool {
        let signature = format!("{name}:{action}");
        let fingerprint = self.llm.page_fingerprint();
        match self.state.stagnation.observe(&signature, &fingerprint) {
            StagnationVerdict::Ok => true,
            StagnationVerdict::SwitchStrategy => self.switch_strategy(name, action, now),
            StagnationVerdict::PauseForUser => {
                self.ui.log(ANTI_LOOP_PAUSE_LOG);
                self.pause_run(ANTI_LOOP_STATUS);
                false
            }
        }
    }

    fn switch_strategy(&mut self, name: &str, action: &Value, now: Instant) -> bool {
        self.ui.log(STAGNANT_LOG);
        let target = action["ref"]
            .as_str()
            .or_else(|| action["selector"].as_str())
            .unwrap_or(NO_REF);
        let signature = format!("{name}({target})");
        if !self.state.failed_actions.contains(&signature) {
            if self.state.failed_actions.len() >= MAX_FAILED_ACTIONS {
                self.state.failed_actions.remove(0);
            }
            self.state.failed_actions.push(signature.clone());
        }
        let allowed = self.retry_failed(&format!("stagnation:{signature}"), STAGNANT_DETAIL, now);
        self.state
            .messages
            .push(json!({"role": "user", "content": ANTI_LOOP_WARNING}));
        allowed
    }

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

    fn pause_run(&mut self, status: &str) {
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
