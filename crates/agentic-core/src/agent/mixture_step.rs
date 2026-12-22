use std::time::Instant;

use serde_json::json;

use super::completion::ActionOutcome;
use super::ports::{ActionExecutor, AgentUi, LlmPort};
use super::reply_slot::{ReplySlot, take_slot};
use super::runtime::{AgentRuntime, TICK_INTERVAL};
use crate::llm::MixtureStage;

const FIRST_STEP: u32 = 0;
const USER_ROLE: &str = "user";
const COMMITTEE_STARTED_LOG: &str = "Committee of models started";
const COMMITTEE_MERGED_LOG: &str = "Committee result merged";
const COMMITTEE_FAILED_LOG: &str = "Committee unavailable, continuing with one model";

#[derive(Debug, Default)]
pub struct MixtureTracker {
    pending: Option<(MixtureStage, ReplySlot)>,
    plan_asked: bool,
    verify_asked: bool,
}

impl<E: ActionExecutor, L: LlmPort, U: AgentUi> AgentRuntime<E, L, U> {
    pub(super) fn poll_mixture(&mut self, now: Instant) -> bool {
        if self.state.mixture.pending.is_some() {
            return self.collect_mixture(now);
        }
        if self.state.step != FIRST_STEP || self.state.mixture.plan_asked {
            return false;
        }
        self.state.mixture.plan_asked = true;
        if !self.launch_mixture(MixtureStage::Plan) {
            return false;
        }
        self.state.pending_at = Some(now + TICK_INTERVAL);
        true
    }

    pub(super) fn request_verify_mixture(&mut self) -> Option<ActionOutcome> {
        if self.state.mixture.verify_asked {
            return None;
        }
        self.state.mixture.verify_asked = true;
        if !self.launch_mixture(MixtureStage::Verify) {
            return None;
        }
        Some(ActionOutcome::Continue {
            observation: MixtureStage::Verify.pending_observation().into(),
        })
    }

    fn launch_mixture(&mut self, stage: MixtureStage) -> bool {
        let slot = ReplySlot::default();
        if !self
            .llm
            .mixture(stage, self.state.messages.clone(), slot.clone())
        {
            return false;
        }
        self.state.mixture.pending = Some((stage, slot));
        self.ui.log(COMMITTEE_STARTED_LOG);
        true
    }

    fn collect_mixture(&mut self, now: Instant) -> bool {
        let Some((stage, slot)) = self.state.mixture.pending.as_ref() else {
            return false;
        };
        let stage = *stage;
        let Some(result) = take_slot(slot) else {
            self.state.pending_at = Some(now + TICK_INTERVAL);
            return true;
        };
        self.state.mixture.pending = None;
        match result {
            Ok(reply) => {
                let text = format!("{}\n{}", stage.injection_header(), reply.content);
                self.state
                    .messages
                    .push(json!({"role": USER_ROLE, "content": text}));
                self.ui.log(COMMITTEE_MERGED_LOG);
            }
            Err(_) => self.ui.log(COMMITTEE_FAILED_LOG),
        }
        false
    }
}
