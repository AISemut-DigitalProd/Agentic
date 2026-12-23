use std::sync::Arc;

use super::ports::{ActionExecutor, AgentUi, LlmPort};
use super::runtime::AgentRuntime;
use crate::curator::{Curator, IdleTracker, TransitionCounts};
use crate::scheduler::ClockPort;
use crate::ui_text;

pub const CURATOR_CHECK_SECS: u64 = 60;

pub(super) struct CuratorHook {
    curator: Curator,
    idle: IdleTracker,
    clock: Arc<dyn ClockPort>,
    last_check: u64,
}

impl CuratorHook {
    pub(super) fn new(curator: Curator, clock: Arc<dyn ClockPort>) -> Self {
        Self {
            curator,
            idle: IdleTracker::new(clock.clone()),
            clock,
            last_check: 0,
        }
    }

    pub(super) fn touch(&self) {
        self.idle.touch();
    }

    pub(super) fn record_use(&self, skill: &str) {
        self.curator
            .usage()
            .record_use(skill, self.clock.now_unix());
    }

    fn check(&mut self) -> Option<TransitionCounts> {
        let now = self.clock.now_unix();
        if now.saturating_sub(self.last_check) < CURATOR_CHECK_SECS {
            return None;
        }
        self.last_check = now;
        self.curator.tick(&self.idle)
    }
}

impl<E: ActionExecutor, L: LlmPort, U: AgentUi> AgentRuntime<E, L, U> {
    pub(super) fn note_activity(&self) {
        if let Some(hook) = &self.automation.curator {
            hook.touch();
        }
    }

    pub(super) fn keep_idle_clock_fresh(&self) {
        let busy = self.state.running
            || self.state.awaiting_completion
            || self.state.question.is_some()
            || self.state.pending_approval.is_some();
        if busy {
            self.note_activity();
        }
    }

    pub(super) fn record_skill_use(&self, skill: &str) {
        if let Some(hook) = &self.automation.curator {
            hook.record_use(skill);
        }
    }

    pub(super) fn run_curator_check(&mut self) {
        let Some(hook) = self.automation.curator.as_mut() else {
            return;
        };
        let Some(counts) = hook.check() else {
            return;
        };
        if counts.archived == 0 {
            return;
        }
        self.ui.log(&ui_text::render(
            ui_text::CURATOR_ARCHIVED_LOG,
            &[("count", &counts.archived.to_string())],
        ));
    }
}
