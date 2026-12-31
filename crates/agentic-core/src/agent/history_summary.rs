use serde_json::Value;

use super::ports::{ActionExecutor, AgentUi, LlmPort};
use super::reply_slot::{ReplySlot, take_slot};
use super::runtime::AgentRuntime;
use crate::context::hygiene::{
    KEEP_TAIL_MESSAGES, PINNED_HEAD, collapse_history, deterministic_summary, history_split,
    needs_history_compression, summary_request,
};
use crate::todo::reinject_todos;
use crate::ui_text::{
    NOTHING_TO_COMPACT_LOG, SUMMARY_APPLIED_LOG, SUMMARY_PENDING_LOG, SUMMARY_STARTED_LOG,
};

const TASK_INDEX: usize = 1;

#[derive(Debug)]
pub struct PendingSummary {
    split: usize,
    min_len: usize,
    anchor: Value,
    slot: ReplySlot,
}

impl PendingSummary {
    fn still_matches(&self, messages: &[Value]) -> bool {
        messages.len() >= self.min_len && messages.get(TASK_INDEX) == Some(&self.anchor)
    }
}

impl<E: ActionExecutor, L: LlmPort, U: AgentUi> AgentRuntime<E, L, U> {
    pub(super) fn compress_history_layer(&mut self) {
        if self.state.pending_summary.is_some() {
            self.apply_pending_summary();
            return;
        }
        let context_tokens = self.llm.context_window_tokens();
        if needs_history_compression(&self.state.messages, context_tokens) {
            self.request_summary();
        }
    }

    pub fn compact_now(&mut self) -> bool {
        if self.state.pending_summary.is_some() {
            self.ui.log(SUMMARY_PENDING_LOG);
            return false;
        }
        if !self.request_summary() {
            self.ui.log(NOTHING_TO_COMPACT_LOG);
            return false;
        }
        true
    }

    fn apply_pending_summary(&mut self) {
        let Some(pending) = self.state.pending_summary.as_ref() else {
            return;
        };
        if !pending.still_matches(&self.state.messages) {
            self.state.pending_summary = None;
            return;
        }
        let Some(result) = take_slot(&pending.slot) else {
            return;
        };
        let split = pending.split;
        self.state.pending_summary = None;
        let messages = &mut self.state.messages;
        let summary = result
            .ok()
            .map(|reply| reply.content.trim().to_string())
            .filter(|text| !text.is_empty())
            .unwrap_or_else(|| deterministic_summary(&messages[PINNED_HEAD..split]));
        collapse_history(messages, split, &summary);
        reinject_todos(messages, &self.state.todos);
        self.ui.log(SUMMARY_APPLIED_LOG);
    }

    fn request_summary(&mut self) -> bool {
        let messages = &self.state.messages;
        let Some(split) = history_split(messages, KEEP_TAIL_MESSAGES) else {
            return false;
        };
        let slot = ReplySlot::default();
        let request = summary_request(&messages[PINNED_HEAD..split]);
        if !self.llm.summarize(request, slot.clone()) {
            let summary = deterministic_summary(&messages[PINNED_HEAD..split]);
            collapse_history(&mut self.state.messages, split, &summary);
            reinject_todos(&mut self.state.messages, &self.state.todos);
            self.ui.log(SUMMARY_APPLIED_LOG);
            return true;
        }
        self.state.pending_summary = Some(PendingSummary {
            split,
            min_len: messages.len(),
            anchor: messages[TASK_INDEX].clone(),
            slot,
        });
        self.ui.log(SUMMARY_STARTED_LOG);
        true
    }
}
