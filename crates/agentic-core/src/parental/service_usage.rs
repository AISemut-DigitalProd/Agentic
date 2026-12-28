use super::quota::Access;
use super::service::ParentalService;

const MAX_TICK_GAP_SECS: u64 = 5;
const SAVE_EVERY_SECS: u64 = 5;

impl ParentalService {
    pub fn usage_tick(&self) -> Option<String> {
        if !self.child_active() {
            self.session_state().usage_mark = None;
            return None;
        }
        self.add_elapsed_usage();
        let Access::Locked { message } = self.access() else {
            self.session_state().lock_announced = false;
            return None;
        };
        let mut state = self.session_state();
        let first = !state.lock_announced;
        state.lock_announced = true;
        drop(state);
        first.then_some(message)
    }

    fn add_elapsed_usage(&self) {
        let now = self.now();
        let mut state = self.session_state();
        let gap = state
            .usage_mark
            .map_or(0, |mark| now.saturating_sub(mark).min(MAX_TICK_GAP_SECS));
        state.usage_mark = Some(now);
        state.unsaved_secs += gap;
        if state.unsaved_secs < SAVE_EVERY_SECS {
            return;
        }
        let secs = std::mem::take(&mut state.unsaved_secs);
        drop(state);
        let _guard = self.exclusive();
        self.ledger.record_usage(self.time().day(), secs).ok();
    }
}
