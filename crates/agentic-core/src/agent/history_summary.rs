use serde_json::Value;

use super::ports::{ActionExecutor, AgentUi, LlmPort};
use super::reply_slot::{ReplySlot, take_slot};
use super::runtime::AgentRuntime;
use crate::context::hygiene::{
    KEEP_TAIL_MESSAGES, PINNED_HEAD, collapse_history, deterministic_summary, history_split,
    needs_history_compression, summary_request,
};
use crate::todo::reinject_todos;
use crate::ui_text::{SUMMARY_APPLIED_LOG, SUMMARY_STARTED_LOG};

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
        if self.context_compress && needs_history_compression(&self.state.messages) {
            self.request_summary();
        }
    }

    pub fn compact_now(&mut self) -> bool {
        let before = self.state.messages.len();
        let compacted_tools = crate::context::hygiene::compact_tool_results(
            &mut self.state.messages,
            &mut self.state.obs_store,
            2,
        );
        let compressed_history = crate::context::hygiene::compress_history(
            &mut self.state.messages,
            4,
            None,
        );
        if compressed_history {
            reinject_todos(&mut self.state.messages, &self.state.todos);
        }
        let changed = compacted_tools > 0 || compressed_history || self.state.messages.len() < before;
        if changed {
            self.ui.log(SUMMARY_APPLIED_LOG);
        }
        changed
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

    fn request_summary(&mut self) {
        let messages = &self.state.messages;
        let Some(split) = history_split(messages, KEEP_TAIL_MESSAGES) else {
            return;
        };
        let slot = ReplySlot::default();
        let request = summary_request(&messages[PINNED_HEAD..split]);
        if !self.llm.summarize(request, slot.clone()) {
            let summary = deterministic_summary(&messages[PINNED_HEAD..split]);
            collapse_history(&mut self.state.messages, split, &summary);
            reinject_todos(&mut self.state.messages, &self.state.todos);
            return;
        }
        self.state.pending_summary = Some(PendingSummary {
            split,
            min_len: messages.len(),
            anchor: messages[TASK_INDEX].clone(),
            slot,
        });
        self.ui.log(SUMMARY_STARTED_LOG);
    }
}
