use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use super::config::CuratorConfig;
use super::state::{CuratorState, load_state, save_state, state_path};
use super::transitions::{TransitionCounts, apply_transitions};
use super::usage::UsageStore;
use crate::diagnostics::{log_ai_error, path_error};
use crate::scheduler::ClockPort;
use crate::skills::SkillLibrary;

pub const STATE_SAVE_STAGE: &str = "curator.state";

pub struct IdleTracker {
    clock: Arc<dyn ClockPort>,
    last_activity: AtomicU64,
}

impl IdleTracker {
    pub fn new(clock: Arc<dyn ClockPort>) -> Self {
        let now = clock.now_unix();
        Self {
            clock,
            last_activity: AtomicU64::new(now),
        }
    }

    pub fn touch(&self) {
        self.last_activity
            .store(self.clock.now_unix(), Ordering::Relaxed);
    }

    pub fn idle_secs(&self) -> u64 {
        self.clock
            .now_unix()
            .saturating_sub(self.last_activity.load(Ordering::Relaxed))
    }
}

pub struct Curator {
    library: SkillLibrary,
    usage: UsageStore,
    state_file: PathBuf,
    config: CuratorConfig,
    clock: Arc<dyn ClockPort>,
}

impl Curator {
    pub fn new(library: SkillLibrary, config: CuratorConfig, clock: Arc<dyn ClockPort>) -> Self {
        let usage = UsageStore::in_skills_dir(library.dir());
        let state_file = state_path(library.dir());
        Self {
            library,
            usage,
            state_file,
            config,
            clock,
        }
    }

    pub fn usage(&self) -> &UsageStore {
        &self.usage
    }

    pub fn state(&self) -> CuratorState {
        load_state(&self.state_file)
    }

    pub fn set_paused(&self, paused: bool) {
        let mut state = self.state();
        state.paused = paused;
        self.persist(&state);
    }

    pub fn tick(&self, tracker: &IdleTracker) -> Option<TransitionCounts> {
        self.maybe_run(tracker.idle_secs())
    }

    pub fn maybe_run(&self, idle_secs: u64) -> Option<TransitionCounts> {
        let mut state = self.state();
        if !self.config.enabled || state.paused || idle_secs < self.config.min_idle_secs {
            return None;
        }
        let now = self.clock.now_unix();
        if state.last_run_at == 0 {
            state.last_run_at = now;
            self.persist(&state);
            return None;
        }
        if now.saturating_sub(state.last_run_at) < self.config.interval_secs {
            return None;
        }
        Some(self.execute(state, now))
    }

    pub fn run_now(&self) -> TransitionCounts {
        self.execute(self.state(), self.clock.now_unix())
    }

    fn execute(&self, mut state: CuratorState, now: u64) -> TransitionCounts {
        let counts = apply_transitions(&self.library, &self.usage, &self.config, now);
        state.last_run_at = now;
        state.run_count = state.run_count.saturating_add(1);
        self.persist(&state);
        counts
    }

    fn persist(&self, state: &CuratorState) {
        if let Err(error) = save_state(&self.state_file, state) {
            log_ai_error(STATE_SAVE_STAGE, &path_error(&self.state_file, &error));
        }
    }
}
