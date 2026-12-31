use std::time::Instant;

use serde_json::{Value, json};

use super::completion::ActionOutcome;
use super::ports::{ActionExecutor, AgentUi, LlmPort};
use super::runtime::AgentRuntime;
use crate::delegate::{DelegateBrief, DelegateOutcome, DelegateRunner, MAX_ACTIVE_WORKERS};
use crate::ui_text;
pub use crate::ui_text::SUBAGENT_DONE_LOG;

pub const DELEGATE_UNAVAILABLE: &str = "Sub-agent workers are not configured.";
pub const SUBAGENT_LIMIT_REACHED: &str =
    "Active sub-agent limit (2) reached — complete this task directly.";
const DELEGATE_ACTION: &str = "delegate_task";
const CUSTOM_LABEL_PREFIXES: [&str; 2] = ["Custom…:", "Custom:"];

impl<E: ActionExecutor, L: LlmPort, U: AgentUi> AgentRuntime<E, L, U> {
    pub fn with_delegate(mut self, runner: DelegateRunner) -> Self {
        self.delegate = Some(runner);
        self
    }

    pub(super) fn delegate_task(&mut self, action: &Value) -> ActionOutcome {
        if let Some(outcome) = self.background_request(action) {
            return outcome;
        }
        let brief = match DelegateBrief::from_action(action) {
            Ok(brief) => brief,
            Err(observation) => return ActionOutcome::Continue { observation },
        };
        match action["background"].as_bool().unwrap_or_default() {
            true => self.start_background(brief),
            false => self.launch_brief(brief),
        }
    }

    pub(super) fn launch_brief(&mut self, brief: DelegateBrief) -> ActionOutcome {
        let Some(runner) = self.delegate.as_ref() else {
            return ActionOutcome::Continue {
                observation: DELEGATE_UNAVAILABLE.into(),
            };
        };
        if self.state.delegates_pending as usize >= MAX_ACTIVE_WORKERS {
            return ActionOutcome::Continue {
                observation: SUBAGENT_LIMIT_REACHED.into(),
            };
        }
        let models = runner.pool_for(&brief);
        let primary = models
            .first()
            .map(|model| model.label.clone())
            .unwrap_or_default();
        self.ui.log(&ui_text::render(
            ui_text::WORKER_START_LOG,
            &[
                ("primary", &primary),
                ("role", &brief.role),
                ("goal", &brief.goal),
            ],
        ));
        let call_id = self.state.active_tool_call_id.take();
        runner.spawn(self.run_serial, call_id, brief, models);
        self.state.delegates_pending = self.state.delegates_pending.saturating_add(1);
        ActionOutcome::Async
    }

    pub(super) fn log_orchestration(&self) {
        let Some(settings) = self
            .delegate
            .as_ref()
            .map(|runner| &runner.settings)
            .filter(|settings| settings.orchestration_enabled())
        else {
            return;
        };
        let lead = settings.orchestrator_label();
        let workers = settings
            .worker_models(None, 0)
            .iter()
            .filter(|model| model.label != lead)
            .count();
        let short = short_label(&lead);
        self.ui.log(&match workers {
            0 => ui_text::render(ui_text::ORCHESTRATION_SINGLE_LOG, &[("short", short)]),
            1 => ui_text::render(ui_text::ORCHESTRATION_ONE_WORKER_LOG, &[("short", short)]),
            n => ui_text::render(
                ui_text::ORCHESTRATION_WORKERS_LOG,
                &[("short", short), ("count", &n.to_string())],
            ),
        });
    }

    pub(super) fn launch_queued_delegate(&mut self, now: Instant) {
        let next_is_delegate = self
            .state
            .tool_queue
            .front()
            .is_some_and(|call| call.name == DELEGATE_ACTION);
        if self.state.delegates_pending > 0 && next_is_delegate {
            self.dispatch_next(now);
        }
    }

    pub(super) fn accept_delegate(&mut self, outcome: DelegateOutcome, now: Instant) {
        if outcome.run != self.run_serial {
            return;
        }
        self.ui.log(SUBAGENT_DONE_LOG);
        self.settle_card(outcome.card.as_ref(), &outcome.report);
        let mut report = outcome.report;
        self.flag_injection(&mut report);
        let message = match outcome.call_id {
            Some(id) => json!({"role": "tool", "tool_call_id": id, "content": report}),
            None => json!({"role": "user", "content": report}),
        };
        self.state.messages.push(message);
        self.state.delegates_pending = self.state.delegates_pending.saturating_sub(1);
        if self.state.delegates_pending > 0 || !self.state.awaiting_completion {
            return;
        }
        self.state.awaiting_completion = false;
        if self.state.running && self.state.pending_at.is_none() {
            self.state.pending_at = Some(now);
        }
    }
}

fn short_label(label: &str) -> &str {
    let trimmed = CUSTOM_LABEL_PREFIXES
        .iter()
        .fold(label, |rest, prefix| rest.trim_start_matches(prefix))
        .trim();
    trimmed.rsplit('/').next().unwrap_or(trimmed).trim()
}
