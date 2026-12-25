#[path = "support/null_ui.rs"]
mod null_ui;

use std::time::Instant;

use agentic_core::agent::{AgentState, ReplyEffect, apply_reply};
use agentic_core::llm::{is_quota_exhausted, is_rate_limit_error};
use null_ui::NullUi;

const DAILY_QUOTA: &str = "All models failed — glm: 429 Rate limit exceeded: free-models-per-day. Add 10 credits to unlock 1000 free model requests per day";
const PLAIN_RATE_LIMIT: &str = "All models failed — glm: HTTP 429 rate limit";

fn running_state() -> AgentState {
    AgentState {
        running: true,
        llm_in_flight: true,
        ..Default::default()
    }
}

#[test]
fn daily_quota_is_told_apart_from_a_plain_rate_limit() {
    assert!(is_quota_exhausted(DAILY_QUOTA));
    assert!(!is_quota_exhausted(PLAIN_RATE_LIMIT));
    assert!(is_rate_limit_error(PLAIN_RATE_LIMIT));
}

#[test]
fn a_used_up_daily_quota_pauses_without_retry_or_handoff() {
    let mut state = running_state();
    let effect = apply_reply(&mut state, Err(DAILY_QUOTA.into()), Instant::now(), &NullUi);
    assert_eq!(effect, ReplyEffect::Stopped);
    assert!(!state.running);
    assert!(state.paused);
    assert_eq!(state.model_retries, 0);
}

#[test]
fn a_plain_rate_limit_backs_off_and_retries() {
    let mut state = running_state();
    let effect = apply_reply(
        &mut state,
        Err(PLAIN_RATE_LIMIT.into()),
        Instant::now(),
        &NullUi,
    );
    assert_eq!(effect, ReplyEffect::Scheduled);
    assert_eq!(state.model_retries, 1);
}
