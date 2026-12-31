use std::cell::RefCell;
use std::time::Instant;

use serde_json::json;

use super::*;
use crate::agent::ports::AgentUi;

#[derive(Default)]
struct CapturingUi {
    logs: RefCell<Vec<String>>,
}

impl AgentUi for CapturingUi {
    fn log(&self, line: &str) {
        self.logs.borrow_mut().push(line.to_string());
    }

    fn status(&self, _text: &str) {}
}

const DAILY_QUOTA_ERROR: &str = "All models failed — OpenRouter Free: Rate limit exceeded: free-models-per-day. Add 10 credits: https://openrouter.ai/settings/credits?utm_source=api (log: /home/u/agentic-ai.log)";
const IMAGE_MESSAGE_ERROR: &str =
    "All models failed — Claude: Request exceeds the maximum allowed number of bytes.";

fn image_state() -> AgentState {
    let mut state = AgentState::default();
    state.messages.push(json!({"role": "user", "content": [
        {"type": "image_url", "image_url": {"url": "data:image/png;base64,AAAA"}},
    ]}));
    state
}

#[test]
fn quota_error_keeps_only_the_first_sentence_per_model() {
    assert_eq!(
        brief_model_error(DAILY_QUOTA_ERROR),
        "OpenRouter Free: Rate limit exceeded: free-models-per-day"
    );
}

#[test]
fn daily_quota_stops_with_a_short_message() {
    let ui = CapturingUi::default();
    let mut state = AgentState::default();
    let effect = apply_model_error(&mut state, DAILY_QUOTA_ERROR, Instant::now(), &ui);
    assert!(matches!(effect, ReplyEffect::Stopped));
    assert!(state.paused);
    assert!(!ui.logs.borrow()[0].contains("openrouter.ai"));
}

#[test]
fn billing_and_content_policy_stop_with_their_own_message() {
    for error in [
        "All models failed — A: Your credit balance is too low",
        "All models failed — A: content_policy_violation",
    ] {
        let ui = CapturingUi::default();
        let mut state = AgentState::default();
        let effect = apply_model_error(&mut state, error, Instant::now(), &ui);
        assert!(matches!(effect, ReplyEffect::Stopped), "{error}");
        assert!(state.paused);
    }
}

#[test]
fn payload_too_large_drops_images_then_retries() {
    let ui = CapturingUi::default();
    let mut state = image_state();
    let effect = apply_model_error(&mut state, IMAGE_MESSAGE_ERROR, Instant::now(), &ui);
    assert!(matches!(effect, ReplyEffect::Scheduled));
    assert!(!state.messages[0].to_string().contains("data:image"));
}

#[test]
fn thinking_signature_strips_reasoning_then_retries() {
    let ui = CapturingUi::default();
    let mut state = AgentState::default();
    state
        .messages
        .push(json!({"role": "assistant", "content": "x", "reasoning_content": "old"}));
    let error = "All models failed — Claude: Invalid `signature` in `thinking` block";
    let effect = apply_model_error(&mut state, error, Instant::now(), &ui);
    assert!(matches!(effect, ReplyEffect::Scheduled));
    assert!(state.messages[0].get("reasoning_content").is_none());
}

#[test]
fn missing_model_is_skipped_and_retried() {
    let ui = CapturingUi::default();
    let mut state = AgentState::default();
    let error = "All models failed — GPT: The model `gpt-9` does not exist (model_not_found)";
    let effect = apply_model_error(&mut state, error, Instant::now(), &ui);
    assert!(matches!(effect, ReplyEffect::Scheduled));
    assert_eq!(state.bad_models, vec!["GPT".to_string()]);
}

const OVERLOADED_ERROR: &str = "All models failed — Z.ai: service may be temporarily overloaded";

#[test]
fn overloaded_models_are_retried_longer_then_give_up() {
    let ui = CapturingUi::default();
    let mut state = AgentState::default();
    let now = Instant::now();
    for _ in 0..outage::MAX_OUTAGE_RETRIES {
        let effect = apply_model_error(&mut state, OVERLOADED_ERROR, now, &ui);
        assert!(matches!(effect, ReplyEffect::Scheduled));
    }
    let effect = apply_model_error(&mut state, OVERLOADED_ERROR, now, &ui);
    assert!(matches!(effect, ReplyEffect::ModelGaveUp(_)));
}

#[test]
fn an_explicit_retry_after_is_honored_up_to_fifteen_minutes() {
    let ui = CapturingUi::default();
    let mut state = AgentState::default();
    let now = Instant::now();
    let error = "All models failed — Z.ai: 429 rate limit, retry after 600";
    apply_model_error(&mut state, error, now, &ui);
    assert_eq!(state.pending_at, Some(now + Duration::from_secs(600)));
}

#[test]
fn the_outage_window_stops_endless_waiting() {
    let ui = CapturingUi::default();
    let mut state = AgentState::default();
    let now = Instant::now();
    let error = "All models failed — Z.ai: 429 rate limit, retry after 900";
    let first = apply_model_error(&mut state, error, now, &ui);
    assert!(matches!(first, ReplyEffect::Scheduled));
    let second = apply_model_error(&mut state, error, now, &ui);
    assert!(matches!(second, ReplyEffect::ModelGaveUp(_)));
}

#[test]
fn the_run_wide_retry_cap_holds_across_successes() {
    let ui = CapturingUi::default();
    let mut state = AgentState {
        run_model_retries: outage::MAX_RUN_MODEL_RETRIES,
        ..AgentState::default()
    };
    let effect = apply_model_error(&mut state, OVERLOADED_ERROR, Instant::now(), &ui);
    assert!(matches!(effect, ReplyEffect::ModelGaveUp(_)));
}

#[test]
fn a_successful_reply_clears_the_streak_but_not_the_run_total() {
    let mut state = AgentState {
        run_model_retries: 5,
        model_retries: 2,
        model_retry_waited: Duration::from_secs(30),
        ..AgentState::default()
    };
    state.reset_model_retry_streak();
    assert_eq!(state.model_retries, 0);
    assert_eq!(state.model_retry_waited, Duration::ZERO);
    assert_eq!(state.run_model_retries, 5);
}

#[test]
fn pausing_for_a_model_error_says_the_model_is_unavailable() {
    let ui = CapturingUi::default();
    let mut state = AgentState::default();
    pause_for_model_error(&mut state, "Z.ai: overloaded", &ui);
    assert!(ui.logs.borrow()[0].starts_with("⚠ Model unavailable (Z.ai: overloaded)"));
    assert!(state.paused && !state.running);
}
