use std::time::{Duration, Instant};

use serde_json::Value;

use super::completion::ActionOutcome;
use super::milestones::MilestoneStatus;
use super::observation::push_observation;
use super::ports::{ActionExecutor, AgentUi, LlmPort};
use super::question::Question;
use super::runtime::AgentRuntime;
use crate::diagnostics::{log_ai_error, path_error};
use crate::guard::verify_gate;
use crate::ui_text;
pub use crate::ui_text::{AUTO_CONTINUE_OFF_LOG, AUTO_CONTINUE_OFF_STATUS};

pub const EMPTY_QUESTION: &str = "Supply a nonempty question to ask_user.";
pub const EPISODE_SAVE_STAGE: &str = "agent.memory.episode";
const CYCLE_LIMIT_OBSERVATION: &str = "ok: need_continuation — paused at the cycle limit";
const DEFAULT_SUMMARY: &str = "done";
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
        if self.state.state_changed
            && !self.state.verify_nagged
            && let Some(files) = &self.files
        {
            let report = crate::ide::run_workspace_syntax_check(&files.workspace);
            if !report.ok {
                self.state.verify_nagged = true;
                let details: Vec<String> = report
                    .items
                    .iter()
                    .take(12)
                    .map(|d| format!("- {}:{} [{}] {}", d.file, d.line, d.severity, d.message))
                    .collect();
                let msg = format!(
                    "AUTO-VALIDATION FAILED ({}):\n{}\nFix all errors and verify again before calling done.",
                    report.tool,
                    if details.is_empty() {
                        report.raw_summary
                    } else {
                        details.join("\n")
                    }
                );
                self.ui.log(&format!("⚠ Auto-validation failed ({})", report.tool));
                return ActionOutcome::Continue { observation: msg };
            } else if report.tool != "none" {
                self.ui.log(&format!("✓ Auto-validation passed ({})", report.tool));
            }
        }
        if let Some(nag) = verify_gate(&mut self.state) {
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
        self.state.paused = false;
        let summary = action["summary"]
            .as_str()
            .unwrap_or(DEFAULT_SUMMARY)
            .to_string();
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
