use serde_json::Value;

use super::completion::ActionOutcome;
use super::ports::{ActionExecutor, AgentUi, LlmPort};
use super::runtime::AgentRuntime;
use crate::delegate::{BackgroundDelegates, BackgroundStatus, DelegateBrief};

pub const BACKGROUND_STARTED: &str = "Background delegate started with handle {handle}. Keep working: poll it with delegate_task poll=\"{handle}\", stop it with cancel=\"{handle}\". If it finishes before you poll, its report arrives at the start of the next turn.";
pub const BACKGROUND_RUNNING: &str = "Background delegate {handle} is still running.";
pub const BACKGROUND_UNKNOWN: &str = "No background delegate has the handle {handle}.";
pub const BACKGROUND_CANCELLED: &str = "Background delegate {handle} was cancelled.";

impl<E: ActionExecutor, L: LlmPort, U: AgentUi> AgentRuntime<E, L, U> {
    pub fn with_background(mut self, background: BackgroundDelegates) -> Self {
        self.background = Some(background);
        self
    }

    pub(super) fn background_request(&self, action: &Value) -> Option<ActionOutcome> {
        let handle = |key: &str| {
            action[key]
                .as_str()
                .map(str::trim)
                .filter(|v| !v.is_empty())
        };
        if let Some(handle) = handle("poll") {
            return Some(self.poll_background(handle));
        }
        if let Some(handle) = handle("cancel") {
            return Some(self.cancel_background(handle));
        }
        None
    }

    pub(super) fn start_background(&mut self, brief: DelegateBrief) -> ActionOutcome {
        let (Some(background), Some(runner)) = (&self.background, &self.delegate) else {
            return observe(super::builtin_delegate::DELEGATE_UNAVAILABLE.to_string());
        };
        let models = runner.pool_for(&brief);
        observe(match background.start(brief, models, None) {
            Ok(handle) => BACKGROUND_STARTED.replace("{handle}", &handle),
            Err(error) => error,
        })
    }

    pub(super) fn background_turn_messages(&self) -> Vec<Value> {
        let Some(background) = &self.background else {
            return Vec::new();
        };
        background
            .take_for_new_turn(self.state.running)
            .iter()
            .map(|result| result.turn_message())
            .collect()
    }

    fn poll_background(&self, handle: &str) -> ActionOutcome {
        let Some(background) = &self.background else {
            return observe(super::builtin_delegate::DELEGATE_UNAVAILABLE.to_string());
        };
        observe(match background.poll(handle) {
            BackgroundStatus::Running => BACKGROUND_RUNNING.replace("{handle}", handle),
            BackgroundStatus::Finished(report) => report,
            BackgroundStatus::Unknown => BACKGROUND_UNKNOWN.replace("{handle}", handle),
        })
    }

    fn cancel_background(&self, handle: &str) -> ActionOutcome {
        let cancelled = self
            .background
            .as_ref()
            .is_some_and(|background| background.cancel(handle));
        let template = match cancelled {
            true => BACKGROUND_CANCELLED,
            false => BACKGROUND_UNKNOWN,
        };
        observe(template.replace("{handle}", handle))
    }
}

fn observe(observation: String) -> ActionOutcome {
    ActionOutcome::Continue { observation }
}
