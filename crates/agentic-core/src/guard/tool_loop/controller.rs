use std::collections::{HashMap, HashSet};
use std::hash::Hash;

use super::super::stagnation::StagnationGuard;
use super::cycle::{CYCLE_HALT_AFTER, CycleDetector};
use super::notice::{LoopSignal, ToolLoopNotice, ToolLoopVerdict};
use super::signature::{ToolCallSignature, result_digest};
use super::thresholds::{
    EXACT_FAILURE_BLOCK_AFTER, EXACT_FAILURE_WARN_AFTER, NO_PROGRESS_BLOCK_AFTER,
    NO_PROGRESS_WARN_AFTER, SAME_TOOL_FAILURE_HALT_AFTER, SAME_TOOL_FAILURE_WARN_AFTER,
    is_failure_tolerant, resets_progress, tracks_no_progress,
};
use super::tracker::PendingToolCall;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CallOutcome<'a> {
    pub failed: bool,
    pub progress_marker: &'a str,
}

#[derive(Debug, Default)]
pub struct ToolLoopGuard {
    exact_failures: HashMap<ToolCallSignature, u32>,
    same_tool_failures: HashMap<String, u32>,
    progress_since_failure: HashSet<ToolCallSignature>,
    no_progress: HashMap<ToolCallSignature, (u64, u32)>,
    cycles: CycleDetector,
    pub(super) pending: Option<PendingToolCall>,
    pub(super) halt: Option<ToolLoopNotice>,
    pub(super) stagnation: StagnationGuard,
    pub(super) stagnation_notice: Option<String>,
    pub(super) last_call_read_only: bool,
}

impl ToolLoopGuard {
    pub fn reset(&mut self) {
        *self = Self::default();
    }

    pub fn before_call(&self, signature: &ToolCallSignature, hard_stop: bool) -> ToolLoopVerdict {
        if !hard_stop {
            return ToolLoopVerdict::Allow;
        }
        let exact = if self.progress_since_failure.contains(signature) {
            0
        } else {
            self.exact_failures.get(signature).copied().unwrap_or(0)
        };
        if exact >= EXACT_FAILURE_BLOCK_AFTER {
            return block(LoopSignal::ExactFailureBlock, signature, exact);
        }
        let repeats = self.no_progress_repeats(signature);
        if repeats >= NO_PROGRESS_BLOCK_AFTER {
            return block(LoopSignal::NoProgressBlock, signature, repeats);
        }
        ToolLoopVerdict::Allow
    }

    pub fn after_call(
        &mut self,
        signature: &ToolCallSignature,
        outcome: CallOutcome,
        hard_stop: bool,
    ) -> ToolLoopVerdict {
        self.cycles
            .record(signature, result_digest(outcome.progress_marker));
        let verdict = if outcome.failed {
            self.after_failure(signature, hard_stop)
        } else {
            self.after_success(signature, outcome.progress_marker)
        };
        match (verdict, self.cycle_verdict(hard_stop)) {
            (ToolLoopVerdict::Allow, Some(cycle)) => cycle,
            (ToolLoopVerdict::Warn(_), Some(cycle)) => cycle,
            (verdict, _) => verdict,
        }
    }

    fn cycle_verdict(&self, hard_stop: bool) -> Option<ToolLoopVerdict> {
        let cycle = self.cycles.detect()?;
        let tools = cycle.tools.join(" -> ");
        if hard_stop && cycle.cycles >= CYCLE_HALT_AFTER {
            let notice = ToolLoopNotice::new(LoopSignal::CycleHalt, &tools, cycle.cycles);
            return Some(ToolLoopVerdict::Halt(notice));
        }
        let notice = ToolLoopNotice::new(LoopSignal::CycleWarning, &tools, cycle.cycles);
        Some(ToolLoopVerdict::Warn(notice))
    }

    fn after_failure(&mut self, signature: &ToolCallSignature, hard_stop: bool) -> ToolLoopVerdict {
        if self.progress_since_failure.remove(signature) {
            self.exact_failures.remove(signature);
        }
        let exact = bump(&mut self.exact_failures, signature.clone());
        let same = bump(&mut self.same_tool_failures, signature.tool.clone());
        self.no_progress.remove(signature);
        let tool = &signature.tool;
        if hard_stop && same >= SAME_TOOL_FAILURE_HALT_AFTER && !is_failure_tolerant(tool) {
            return ToolLoopVerdict::Halt(ToolLoopNotice::new(
                LoopSignal::SameToolFailureHalt,
                tool,
                same,
            ));
        }
        if exact >= EXACT_FAILURE_WARN_AFTER {
            return warn(LoopSignal::ExactFailureWarning, signature, exact);
        }
        if same >= SAME_TOOL_FAILURE_WARN_AFTER {
            return warn(LoopSignal::SameToolFailureWarning, signature, same);
        }
        ToolLoopVerdict::Allow
    }

    fn after_success(&mut self, signature: &ToolCallSignature, marker: &str) -> ToolLoopVerdict {
        self.exact_failures.remove(signature);
        self.same_tool_failures.remove(&signature.tool);
        if !tracks_no_progress(&signature.tool) {
            self.no_progress.remove(signature);
            self.mark_progress_if_resetting(&signature.tool);
            return ToolLoopVerdict::Allow;
        }
        let digest = result_digest(marker);
        let repeats = match self.no_progress.get(signature) {
            Some((previous, count)) if *previous == digest => count + 1,
            _ => 1,
        };
        self.no_progress
            .insert(signature.clone(), (digest, repeats));
        if repeats >= NO_PROGRESS_WARN_AFTER {
            return warn(LoopSignal::NoProgressWarning, signature, repeats);
        }
        self.mark_progress_if_resetting(&signature.tool);
        ToolLoopVerdict::Allow
    }

    fn mark_progress_if_resetting(&mut self, tool: &str) {
        if !resets_progress(tool) {
            return;
        }
        self.progress_since_failure
            .extend(self.exact_failures.keys().cloned());
        self.same_tool_failures.clear();
    }

    fn no_progress_repeats(&self, signature: &ToolCallSignature) -> u32 {
        if !tracks_no_progress(&signature.tool) {
            return 0;
        }
        self.no_progress
            .get(signature)
            .map(|(_, repeats)| *repeats)
            .unwrap_or(0)
    }
}

fn bump<K: Eq + Hash>(counts: &mut HashMap<K, u32>, key: K) -> u32 {
    let count = counts.entry(key).or_insert(0);
    *count += 1;
    *count
}

fn warn(signal: LoopSignal, signature: &ToolCallSignature, count: u32) -> ToolLoopVerdict {
    ToolLoopVerdict::Warn(ToolLoopNotice::new(signal, &signature.tool, count))
}

fn block(signal: LoopSignal, signature: &ToolCallSignature, count: u32) -> ToolLoopVerdict {
    ToolLoopVerdict::Block(ToolLoopNotice::new(signal, &signature.tool, count))
}
