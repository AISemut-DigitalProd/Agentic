use std::borrow::Cow;
use std::future::{Future, ready};
use std::pin::pin;
use std::task::{Context, Poll, Waker};

use serde_json::{Value, json};

use super::completion::ActionOutcome;
use super::ports::{ActionExecutor, AgentUi, LlmPort};
use super::runtime::AgentRuntime;
use super::write_summary::{
    COMMIT_SKILL_TOOL, CREATE_SKILL_TOOL, gated_subsystem, write_summary, writes_memory_text,
};
use crate::safety::screen_memory_text;
use crate::tools::ACTION_KEY;
use crate::ui_text::{self, MEMORY_REJECTED_LOG, WRITE_STAGED_LOG};
use crate::write_approval::{
    ApprovalFuture, DENIED_MESSAGE, InlineApprovalPort, Subsystem, WriteOrigin, evaluate_gate,
};

const TEXT_KEY: &str = "text";
const STAGE_FAILED: &str = "Could not stage this write for approval, so it was not saved.";

struct StagingPort;

impl InlineApprovalPort for StagingPort {
    fn confirm(&self, _summary: &str) -> ApprovalFuture<'_> {
        Box::pin(ready(None))
    }
}

fn resolve_now<T>(future: impl Future<Output = T>) -> Option<T> {
    let mut future = pin!(future);
    match future
        .as_mut()
        .poll(&mut Context::from_waker(Waker::noop()))
    {
        Poll::Ready(value) => Some(value),
        Poll::Pending => None,
    }
}

fn observe(observation: impl Into<String>) -> ActionOutcome {
    ActionOutcome::Continue {
        observation: observation.into(),
    }
}

impl<E: ActionExecutor, L: LlmPort, U: AgentUi> AgentRuntime<E, L, U> {
    pub(super) fn guard_write<'a>(
        &mut self,
        name: &str,
        action: &'a Value,
    ) -> Result<Cow<'a, Value>, ActionOutcome> {
        let Some(subsystem) = gated_subsystem(name, action) else {
            return Ok(Cow::Borrowed(action));
        };
        let action = self.screen_memory_action(name, action)?;
        match self.stage_write(subsystem, name, &action) {
            Some(observation) => Err(observe(observation)),
            None => Ok(action),
        }
    }

    fn screen_memory_action<'a>(
        &self,
        name: &str,
        action: &'a Value,
    ) -> Result<Cow<'a, Value>, ActionOutcome> {
        let text = action[TEXT_KEY].as_str().unwrap_or_default();
        if text.is_empty() || !writes_memory_text(name, action) {
            return Ok(Cow::Borrowed(action));
        }
        let clean = screen_memory_text(text).map_err(|reason| {
            self.ui.log(&ui_text::render(
                MEMORY_REJECTED_LOG,
                &[("reason", &reason)],
            ));
            observe(reason)
        })?;
        if clean == text {
            return Ok(Cow::Borrowed(action));
        }
        let mut redacted = action.clone();
        redacted[TEXT_KEY] = clean.into();
        Ok(Cow::Owned(redacted))
    }

    pub(super) fn stage_write(
        &mut self,
        subsystem: Subsystem,
        name: &str,
        action: &Value,
    ) -> Option<String> {
        let origin = self.safeguards.origin();
        let summary = write_summary(name, action);
        let gate = self.safeguards.write_gate.as_ref()?;
        let decision = resolve_now(evaluate_gate(
            &gate.config,
            subsystem,
            origin,
            &summary,
            &StagingPort,
        ));
        let Some(decision) = decision else {
            return Some(DENIED_MESSAGE.to_string());
        };
        if decision.allow {
            return None;
        }
        if decision.stage && !self.persist_stage(subsystem, name, action, &summary, origin) {
            return Some(STAGE_FAILED.to_string());
        }
        decision.message
    }

    fn persist_stage(
        &mut self,
        subsystem: Subsystem,
        name: &str,
        action: &Value,
        summary: &str,
        origin: WriteOrigin,
    ) -> bool {
        let payload = self.staged_payload(name, action);
        let Some(gate) = self.safeguards.write_gate.as_ref() else {
            return false;
        };
        let staged = gate
            .store
            .stage_write(subsystem, name, summary, origin, payload);
        if staged.is_err() {
            return false;
        }
        self.ui.log(&ui_text::render(
            WRITE_STAGED_LOG,
            &[("subsystem", subsystem.as_str()), ("summary", summary)],
        ));
        true
    }

    fn staged_payload(&mut self, name: &str, action: &Value) -> Value {
        if name != COMMIT_SKILL_TOOL {
            return action.clone();
        }
        match self.state.skill_draft.take() {
            Some((skill, content)) => {
                json!({ACTION_KEY: CREATE_SKILL_TOOL, "name": skill, "content": content})
            }
            None => action.clone(),
        }
    }
}
