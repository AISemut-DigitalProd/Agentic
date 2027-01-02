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

const MAX_AUTO_VALIDATION_RETRIES: u32 = 3;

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
        let mut unresolved_validation: Option<String> = None;
        if self.state.state_changed
            && let Some(files) = &self.files
        {
            let report = crate::ide::run_workspace_syntax_check(&files.workspace);
            if !report.ok {
                let details: Vec<String> = report
                    .items
                    .iter()
                    .take(12)
                    .map(|d| format!("- {}:{}:{} [{}] {}", d.file, d.line, d.column, d.severity, d.message))
                    .collect();
                let detail_text = if details.is_empty() {
                    report.raw_summary.clone()
                } else {
                    details.join("\n")
                };
                if self.state.auto_fix_attempts < MAX_AUTO_VALIDATION_RETRIES {
                    self.state.auto_fix_attempts += 1;
                    self.state.verified = false;
                    self.state.verify_nagged = true;
                    let attempt = self.state.auto_fix_attempts;
                    let msg = format!(
                        "AUTO-VALIDATION FAILED ({}, repair attempt {attempt}/{MAX_AUTO_VALIDATION_RETRIES}):\n{detail_text}\nFix the root cause with `patch_file`, `write_file`, or `apply_multi_patch`, re-run checks, and only call `done` once clean.",
                        report.tool
                    );
                    self.ui.log(&format!(
                        "⚠ Auto-validation failed ({}) — self-repair {attempt}/{MAX_AUTO_VALIDATION_RETRIES}",
                        report.tool
                    ));
                    return ActionOutcome::Continue { observation: msg };
                }
                self.ui.log(&format!(
                    "⚠ Auto-validation still failing after {MAX_AUTO_VALIDATION_RETRIES} repair attempts ({})",
                    report.tool
                ));
                unresolved_validation = Some(format!(
                    "\n\n⚠ Unresolved validation errors ({}):\n{detail_text}",
                    report.tool
                ));
            } else if report.tool != "none" {
                self.state.auto_fix_attempts = 0;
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
        let mut summary = action["summary"]
            .as_str()
            .unwrap_or(DEFAULT_SUMMARY)
            .to_string();
        if let Some(warn) = unresolved_validation {
            summary.push_str(&warn);
        }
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
