use std::time::{Duration, Instant};

use serde_json::{Value, json};

use super::milestones::{Milestone, MilestoneStatus};
use super::ports::{ActionExecutor, AgentUi, LlmPort};
use super::runtime::AgentRuntime;
use super::status::set_status;
use crate::handoff::{HandoffInput, HandoffState};

pub const HANDOFF_DELAY: Duration = Duration::from_millis(1200);
const NO_CYCLE_LIMIT: u32 = 0;
const CYCLE_LIMIT_STATUS: &str = "Paused (cycle limit)";
const RUNNING_PAGE_SUMMARY: &str = "Eksekusi sedang berjalan di halaman aktif.";

impl<E: ActionExecutor, L: LlmPort, U: AgentUi> AgentRuntime<E, L, U> {
    pub(super) fn trigger_handoff(
        &mut self,
        action: Option<&Value>,
        reason: &str,
        now: Instant,
    ) -> bool {
        if !self.continuation.auto_continue {
            return false;
        }
        let max_cycles = self.continuation.max_cycles;
        if max_cycles > NO_CYCLE_LIMIT && self.state.cycle >= max_cycles {
            self.ui.log(&format!(
                "⛔ Auto-Continuation cycle limit ({max_cycles}) reached — paused for review."
            ));
            self.state.running = false;
            self.state.paused = true;
            self.state.pending_at = None;
            set_status(&mut self.state, &self.ui, CYCLE_LIMIT_STATUS);
            return false;
        }
        let handoff = self.build_handoff(action, reason);
        self.seed_milestones(&handoff);
        self.reset_for_cycle(handoff.cycle_index);
        self.state.messages = vec![json!({"role": "user", "content": handoff.to_prompt()})];
        self.state.active_handoff = Some(handoff);
        self.refresh_system_prompt();
        let cycle = self.state.cycle;
        let notice = format!("Auto-Continuing… Job #{cycle} ({reason})");
        self.ui.log(&format!("↻ {notice}"));
        self.state.handoff_notice = Some(notice);
        set_status(
            &mut self.state,
            &self.ui,
            &format!("Job #{cycle} · Running"),
        );
        self.save_run(false);
        self.state.pending_at = Some(now + HANDOFF_DELAY);
        true
    }

    fn build_handoff(&self, action: Option<&Value>, reason: &str) -> HandoffState {
        let url = self
            .executor
            .page_view()
            .map(|view| view.url)
            .unwrap_or_default();
        let last_summary = if self.state.last_summary.is_empty() {
            RUNNING_PAGE_SUMMARY
        } else {
            self.state.last_summary.as_str()
        };
        HandoffState::from_action(&HandoffInput {
            action,
            original_goal: &self.state.task,
            fallback_url: &url,
            milestones: &self.state.milestones,
            last_summary,
            cycle_index: self.state.cycle + 1,
            reason,
        })
    }

    fn seed_milestones(&mut self, handoff: &HandoffState) {
        if !self.state.milestones.is_empty() {
            return;
        }
        let done = handoff
            .completed_milestones
            .iter()
            .map(|title| (title, MilestoneStatus::Done));
        let remaining = handoff
            .remaining_milestones
            .iter()
            .enumerate()
            .map(|(index, title)| match index {
                0 => (title, MilestoneStatus::InProgress),
                _ => (title, MilestoneStatus::Pending),
            });
        self.state.milestones = done
            .chain(remaining)
            .map(|(title, status)| Milestone {
                title: title.clone(),
                status,
                note: String::new(),
            })
            .collect();
    }

    fn reset_for_cycle(&mut self, cycle: u32) {
        let state = &mut self.state;
        state.cycle = cycle;
        state.step = 0;
        state.model_retries = 0;
        state.stagnation.reset();
        state.retry_budget.reset();
        state.tool_queue.clear();
        state.active_tool_call_id = None;
        state.running = true;
        state.paused = false;
    }
}
