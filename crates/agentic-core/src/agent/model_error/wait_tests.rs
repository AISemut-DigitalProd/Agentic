use std::cell::RefCell;
use std::time::{Duration, Instant};

use super::*;
use crate::agent::ports::AgentUi;

#[derive(Default)]
struct SilentUi {
    logs: RefCell<Vec<String>>,
}

impl AgentUi for SilentUi {
    fn log(&self, line: &str) {
        self.logs.borrow_mut().push(line.to_string());
    }

    fn status(&self, _text: &str) {}
}

const OVERLOADED_ERROR: &str = "All models failed — Z.ai: 529 overloaded";

#[test]
fn retries_accumulate_the_time_spent_waiting_for_the_provider() {
    let ui = SilentUi::default();
    let mut state = AgentState::default();
    let now = Instant::now();
    apply_model_error(&mut state, OVERLOADED_ERROR, now, &ui);
    apply_model_error(&mut state, OVERLOADED_ERROR, now, &ui);
    assert_eq!(state.run_model_retries, 2);
    assert!(state.run_model_wait >= Duration::from_secs(2));
    state.reset_model_retry_streak();
    assert!(state.run_model_wait >= Duration::from_secs(2));
}

#[test]
fn pausing_for_a_model_error_remembers_why() {
    let ui = SilentUi::default();
    let mut state = AgentState::default();
    pause_for_model_error(&mut state, "Z.ai: overloaded", &ui);
    assert_eq!(state.model_failure.as_deref(), Some("Z.ai: overloaded"));
}
