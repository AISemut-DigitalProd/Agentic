use super::controller::{CallOutcome, ToolLoopGuard};
use super::notice::{ToolLoopNotice, ToolLoopVerdict};
use super::signature::{ToolCallSignature, looks_failed};
use crate::tools::is_read_only;

const WARNING_LABEL: &str = "Tool loop warning";
const HALT_LABEL: &str = "Tool loop hard stop";
const STAGNATION_LABEL: &str = "Stagnation";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PendingToolCall {
    signature: ToolCallSignature,
    page_marker: String,
    failed: bool,
}

impl ToolLoopGuard {
    pub fn begin_call(&mut self, signature: ToolCallSignature, page_marker: String) {
        self.last_call_read_only = is_read_only(&signature.tool);
        self.pending = Some(PendingToolCall {
            signature,
            page_marker,
            failed: false,
        });
    }

    pub fn clear_pending(&mut self) {
        self.pending = None;
    }

    pub fn mark_failed(&mut self) {
        if let Some(pending) = self.pending.as_mut() {
            pending.failed = true;
        }
    }

    pub fn settle(&mut self, result: String, hard_stop: bool) -> String {
        let Some(pending) = self.pending.take() else {
            return result;
        };
        let marker = format!("{}{result}", pending.page_marker);
        let outcome = CallOutcome {
            failed: pending.failed || looks_failed(&result),
            progress_marker: &marker,
        };
        match self.after_call(&pending.signature, outcome, hard_stop) {
            ToolLoopVerdict::Warn(notice) => notice.append_to(&result, WARNING_LABEL),
            ToolLoopVerdict::Halt(notice) => {
                let guided = notice.append_to(&result, HALT_LABEL);
                self.halt = Some(notice);
                guided
            }
            ToolLoopVerdict::Allow | ToolLoopVerdict::Block(_) => self.append_stagnation(result),
        }
    }

    pub fn observe_screen(&mut self, change: &str) {
        if self.last_call_read_only {
            return;
        }
        if let Some(notice) = self.stagnation.observe(change) {
            self.stagnation_notice = Some(notice);
        }
    }

    fn append_stagnation(&mut self, result: String) -> String {
        match self.stagnation_notice.take() {
            Some(notice) => format!("{result}\n\n[{STAGNATION_LABEL}: {notice}]"),
            None => result,
        }
    }

    pub fn halt_pending(&self) -> bool {
        self.halt.is_some()
    }

    pub fn take_halt(&mut self) -> Option<ToolLoopNotice> {
        self.halt.take()
    }
}
