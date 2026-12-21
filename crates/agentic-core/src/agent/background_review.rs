use serde_json::{Value, json};

use super::ports::{ActionExecutor, AgentUi, LlmPort};
use super::reply_slot::{ReplySlot, take_slot};
use super::runtime::AgentRuntime;
use crate::ui_text;
pub use crate::ui_text::{REVIEW_FAILED_LOG, REVIEW_STARTED_LOG};

pub const REVIEW_INTERVAL_TURNS: u32 = 10;
pub const REVIEW_INSTRUCTION: &str = "Background review. Do not continue the task. Review the conversation above and decide whether anything should be saved for future sessions.\n\
Memory has two stores: target \"user\" for who the user is (preferences, style, expectations) and target \"memory\" for facts about the environment (tool quirks, conventions, paths). One fact goes to one store.\n\
Skills capture how to do a class of task: learn a new class-level skill when a reusable procedure emerged, or evolve an existing skill with a lesson when one was wrong, missing, or outdated.\n\
Reply with one JSON object only, no prose:\n\
{\"memory\": [{\"target\": \"user|memory\", \"text\": \"...\"}], \"learn_skill\": [{\"name\": \"...\", \"description\": \"...\", \"tags\": [\"...\"], \"steps\": [\"...\"], \"verification\": \"...\", \"pitfalls\": [\"...\"]}], \"evolve_skill\": [{\"name\": \"...\", \"lesson\": \"...\", \"target\": \"optional exact text\", \"replacement\": \"optional new text\"}]}\n\
Use empty arrays when nothing is worth saving.";

const REVIEW_ROLE: &str = "user";

#[derive(Debug, Default)]
pub struct ReviewTracker {
    pending: Option<ReplySlot>,
    reviewed_step: u32,
}

impl ReviewTracker {
    pub fn is_pending(&self) -> bool {
        self.pending.is_some()
    }
}

pub fn review_due(step: u32, reviewed_step: u32, pending: bool) -> bool {
    let since = if step < reviewed_step {
        step
    } else {
        step - reviewed_step
    };
    !pending && since >= REVIEW_INTERVAL_TURNS
}

pub fn review_request(messages: &[Value]) -> Vec<Value> {
    let mut request = messages.to_vec();
    request.push(json!({"role": REVIEW_ROLE, "content": REVIEW_INSTRUCTION}));
    request
}

impl<E: ActionExecutor, L: LlmPort, U: AgentUi> AgentRuntime<E, L, U> {
    pub(super) fn background_review_layer(&mut self) {
        self.collect_review();
        let review = &self.state.review;
        let due = review_due(self.state.step, review.reviewed_step, review.is_pending());
        if self.state.running && due {
            self.request_review();
        }
    }

    fn request_review(&mut self) {
        self.state.review.reviewed_step = self.state.step;
        let slot = ReplySlot::default();
        if !self
            .llm
            .summarize(review_request(&self.state.messages), slot.clone())
        {
            return;
        }
        self.state.review.pending = Some(slot);
        self.ui.log(REVIEW_STARTED_LOG);
    }

    fn collect_review(&mut self) {
        let Some(slot) = self.state.review.pending.as_ref() else {
            return;
        };
        let Some(result) = take_slot(slot) else {
            return;
        };
        self.state.review.pending = None;
        match result {
            Ok(reply) => self.apply_review_reply(&reply.content),
            Err(error) => self.ui.log(&ui_text::render(
                ui_text::REVIEW_FAILED_DETAIL_LOG,
                &[("error", &error)],
            )),
        }
    }
}
