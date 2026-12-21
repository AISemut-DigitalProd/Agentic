#[path = "support/null_ui.rs"]
mod null_ui;
#[path = "support/replies.rs"]
mod replies;

use std::time::Instant;

use agentic_core::agent::{AgentState, EMPTY_BUDGET_STOP_STATUS, ReplyEffect, apply_reply};
use agentic_core::guard::{COSTLY_EMPTY_INPUT_TOKENS, trim_repetition};
use null_ui::NullUi;
use replies::{MODEL_LABEL, reply_with_calls, text_reply};

const EMPTY_FAILURE: &str =
    "All models failed — Qwen: empty stream (no content/tool_calls) [finish_reason=stop]";
const REASONING_FAILURE: &str =
    "All models failed — Qwen: reasoning only (no content/tool_calls) [finish_reason=stop]";
const REPEATED_PHRASE: &str =
    "Saya akan mengklik tombol simpan sekarang juga agar perubahan tersimpan aman. ";
const PHRASE_REPEATS: usize = 20;

fn running_state() -> AgentState {
    AgentState {
        running: true,
        llm_in_flight: true,
        ..Default::default()
    }
}

fn empty(state: &mut AgentState) -> ReplyEffect {
    apply_reply(state, Ok(text_reply("   ")), Instant::now(), &NullUi)
}

fn fallback_to_model() -> ReplyEffect {
    ReplyEffect::EmptyReplyFallback(vec![MODEL_LABEL.to_string()])
}

#[test]
fn first_empty_reply_retries_the_same_model() {
    let mut state = running_state();
    assert_eq!(empty(&mut state), ReplyEffect::Scheduled);
    assert_eq!(state.empty_replies.streak(), 1);
    assert!(state.pending_at.is_some());
    assert!(state.messages.is_empty());
}

#[test]
fn two_consecutive_empty_replies_switch_to_a_fallback() {
    let mut state = running_state();
    empty(&mut state);
    assert_eq!(empty(&mut state), fallback_to_model());
    assert_eq!(state.empty_replies.streak(), 0);
}

#[test]
fn a_real_reply_resets_the_empty_streak() {
    let mut state = running_state();
    empty(&mut state);
    let now = Instant::now();
    apply_reply(&mut state, Ok(reply_with_calls(&["click"])), now, &NullUi);
    assert_eq!(state.empty_replies.streak(), 0);
    assert_eq!(empty(&mut state), ReplyEffect::Scheduled);
}

#[test]
fn a_costly_empty_reply_switches_at_once() {
    let mut state = running_state();
    let reply = agentic_core::llm::ChatReply {
        input_tokens: COSTLY_EMPTY_INPUT_TOKENS,
        ..text_reply("")
    };
    let effect = apply_reply(&mut state, Ok(reply), Instant::now(), &NullUi);
    assert_eq!(effect, fallback_to_model());
}

#[test]
fn empty_stream_errors_count_as_empty_replies() {
    let mut state = running_state();
    let now = Instant::now();
    let first = apply_reply(&mut state, Err(EMPTY_FAILURE.into()), now, &NullUi);
    assert_eq!(first, ReplyEffect::Scheduled);
    assert_eq!(state.model_retries, 0);
    let second = apply_reply(&mut state, Err(EMPTY_FAILURE.into()), now, &NullUi);
    assert_eq!(second, fallback_to_model());
}

#[test]
fn reasoning_only_errors_use_the_normal_model_retry() {
    let mut state = running_state();
    let effect = apply_reply(
        &mut state,
        Err(REASONING_FAILURE.into()),
        Instant::now(),
        &NullUi,
    );
    assert_eq!(effect, ReplyEffect::Scheduled);
    assert_eq!(state.model_retries, 1);
    assert_eq!(state.empty_replies.streak(), 0);
}

#[test]
fn exhausted_retry_budget_stops_gracefully() {
    let mut state = running_state();
    empty(&mut state);
    empty(&mut state);
    assert_eq!(empty(&mut state), ReplyEffect::Stopped);
    assert!(!state.running);
    assert_eq!(state.status_text, EMPTY_BUDGET_STOP_STATUS);
}

#[test]
fn repeated_text_is_trimmed_before_it_is_stored() {
    let mut state = running_state();
    let content = REPEATED_PHRASE.repeat(PHRASE_REPEATS);
    let reply = agentic_core::llm::ChatReply {
        content: content.clone(),
        ..reply_with_calls(&["click"])
    };
    apply_reply(&mut state, Ok(reply), Instant::now(), &NullUi);
    let stored = state.messages[0]["content"].as_str().unwrap();
    assert_eq!(stored, REPEATED_PHRASE.trim_end());
    assert_eq!(Some(stored.to_string()), trim_repetition(&content));
}
