use std::time::{Duration, Instant};

use serde_json::Value;

use super::completion::ActionOutcome;
use super::milestones::MilestoneStatus;
use super::observation::push_observation;
use super::ports::{ActionExecutor, AgentUi, LlmPort};
use super::question::Question;
use super::runtime::AgentRuntime;
use crate::diagnostics::{log_ai_error, path_error};
use crate::guard::{
    brief_answer_gate, denial_gate, failure_gate, grounded_numbers_gate, honest_summary,
    promise_gate, remember_rejected_answer, shrunk_answer_gate, unbacked_claim_gate, verify_gate,
};
use crate::ui_text;
pub use crate::ui_text::{AUTO_CONTINUE_OFF_LOG, AUTO_CONTINUE_OFF_STATUS};

pub const EMPTY_QUESTION: &str = "Supply a nonempty question to ask_user.";
pub const EPISODE_SAVE_STAGE: &str = "agent.memory.episode";
const CYCLE_LIMIT_OBSERVATION: &str = "ok: need_continuation — paused at the cycle limit";
const DEFAULT_SUMMARY: &str = "done";
const STEERING_BEFORE_DONE: &str = "Not finished yet: the user sent a new message while you were working. Read it and act on it before calling done.";
const MODEL_CHECKPOINT: &str = "model checkpoint";
const WAIT_FOR_DEFAULT_MS: u64 = 1200;
const WAIT_FOR_MIN_MS: u64 = 200;
const WAIT_FOR_MAX_MS: u64 = 8000;

impl<E: ActionExecutor, L: LlmPort, U: AgentUi> AgentRuntime<E, L, U> {
    pub(super) fn ask_user(&mut self, action: &Value) -> ActionOutcome {
        match Question::from_action(action) {
            Some(question) => ActionOutcome::AskUser { question },
            None => ActionOutcome::Continue {
                observation: EMPTY_QUESTION.into(),
            },
        }
    }

    pub(super) fn done(&mut self, action: &Value) -> ActionOutcome {
        if !self.state.steering.is_empty() {
            return ActionOutcome::Continue {
                observation: STEERING_BEFORE_DONE.into(),
            };
        }
        let claimed = action["summary"].as_str().unwrap_or(DEFAULT_SUMMARY);
        let nag = promise_gate(&mut self.state, claimed)
            .or_else(|| unbacked_claim_gate(&mut self.state, claimed))
            .or_else(|| denial_gate(&mut self.state))
            .or_else(|| failure_gate(&mut self.state))
            .or_else(|| verify_gate(&mut self.state))
            .or_else(|| brief_answer_gate(&mut self.state, claimed))
            .or_else(|| shrunk_answer_gate(&mut self.state, claimed))
            .or_else(|| grounded_numbers_gate(&mut self.state, claimed));
        if let Some(nag) = nag {
            remember_rejected_answer(&mut self.state, claimed);
            self.ui.log(nag.log);
            return ActionOutcome::Continue {
                observation: nag.message,
            };
        }
        if let Some(pending) = self.request_verify_mixture() {
            return pending;
        }
        for milestone in &mut self.state.milestones {
            if milestone.status == MilestoneStatus::InProgress {
                milestone.status = MilestoneStatus::Done;
            }
        }
        self.state.todos.finish_in_progress();
        self.state.paused = false;
        let summary = honest_summary(&self.state, claimed);
        self.record_done_episode(&summary);
        ActionOutcome::Done { summary }
    }

    fn record_done_episode(&self, summary: &str) {
        let task = self.state.task.trim();
        if task.is_empty() {
            return;
        }
        if let Some(memory) = &self.memory {
            let episode = format!("{task} → {}", summary.trim());
            if let Err(error) = memory.record_episode(&episode) {
                log_ai_error(
                    EPISODE_SAVE_STAGE,
                    &path_error(&memory.episode_log_path(), &error),
                );
            }
        }
    }

    pub(super) fn need_continuation(&mut self, action: &Value, now: Instant) -> ActionOutcome {
        if self.trigger_handoff(Some(action), MODEL_CHECKPOINT, now) {
            return ActionOutcome::Handled;
        }
        if self.state.paused {
            push_observation(&mut self.state, CYCLE_LIMIT_OBSERVATION);
            return ActionOutcome::Handled;
        }
        self.ui.log(AUTO_CONTINUE_OFF_LOG);
        ActionOutcome::Pause {
            observation: "ok: need_continuation".into(),
            status: AUTO_CONTINUE_OFF_STATUS.into(),
        }
    }

    pub(super) fn wait_for(&mut self, action: &Value) -> ActionOutcome {
        let ms = action["ms"]
            .as_u64()
            .unwrap_or(WAIT_FOR_DEFAULT_MS)
            .clamp(WAIT_FOR_MIN_MS, WAIT_FOR_MAX_MS);
        let ms_text = ms.to_string();
        self.ui
            .log(&ui_text::render(ui_text::WAIT_FOR_LOG, &[("ms", &ms_text)]));
        ActionOutcome::Wait {
            observation: format!("ok: wait_for ms={ms}"),
            delay: Duration::from_millis(ms),
        }
    }
}
