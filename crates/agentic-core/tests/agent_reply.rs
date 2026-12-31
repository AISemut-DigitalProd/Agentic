#[path = "support/null_ui.rs"]
mod null_ui;
#[path = "support/replies.rs"]
mod replies;

use std::time::{Duration, Instant};

use agentic_core::agent::{AgentState, ReplyEffect, apply_reply};
use null_ui::NullUi;
use replies::{MODEL_LABEL, reply_with_call, reply_with_calls, text_reply};
use serde_json::{Value, json};

const UNREACHABLE: &str = "All models failed — Qwen: connection refused";

fn running_state() -> AgentState {
    AgentState {
        running: true,
        llm_in_flight: true,
        ..Default::default()
    }
}

#[test]
fn tool_calls_become_assistant_message_and_queue() {
    let mut state = running_state();
    let effect = apply_reply(
        &mut state,
        Ok(reply_with_calls(&["click", "ask_user"])),
        Instant::now(),
        &NullUi,
    );
    assert_eq!(effect, ReplyEffect::DispatchQueue);
    let msg = state.messages.last().unwrap();
    assert_eq!(msg["role"], "assistant");
    assert_eq!(msg["content"], Value::Null);
    assert_eq!(msg["tool_calls"][0]["function"]["arguments"], "{}");
    assert_eq!(msg["tool_calls"][0]["type"], "function");
    assert_eq!(state.tool_queue.front().unwrap().name, "ask_user");
    assert_eq!(state.tool_queue.len(), 2);
    assert!(!state.llm_in_flight);
    assert_eq!(state.preferred_model.as_deref(), Some(MODEL_LABEL));
    assert_eq!((state.run_input_tokens, state.run_output_tokens), (10, 2));
}

#[test]
fn tool_call_arguments_are_serialized_as_text() {
    let mut state = running_state();
    let reply = reply_with_call("navigate", json!({"url":"https://example.com"}));
    apply_reply(&mut state, Ok(reply), Instant::now(), &NullUi);
    let arguments = &state.messages[0]["tool_calls"][0]["function"]["arguments"];
    assert_eq!(arguments, r#"{"url":"https://example.com"}"#);
}

#[test]
fn json_text_reply_executes_action() {
    let mut state = running_state();
    let effect = apply_reply(
        &mut state,
        Ok(text_reply("{\"action\":\"done\",\"summary\":\"ok\"}")),
        Instant::now(),
        &NullUi,
    );
    assert_eq!(
        effect,
        ReplyEffect::ExecuteAction(json!({"action":"done","summary":"ok"}))
    );
    assert_eq!(state.messages.last().unwrap()["role"], "assistant");
}

#[test]
fn prose_reply_becomes_the_final_answer_and_stays_in_history() {
    let mut state = running_state();
    let effect = apply_reply(
        &mut state,
        Ok(text_reply("  1 USD = 18.429 IDR (frankfurter.app)  ")),
        Instant::now(),
        &NullUi,
    );
    assert_eq!(
        effect,
        ReplyEffect::ExecuteAction(
            json!({"action":"done","summary":"1 USD = 18.429 IDR (frankfurter.app)"})
        )
    );
    let last = state.messages.last().unwrap();
    assert_eq!(last["role"], "assistant");
    assert_eq!(last["content"], "  1 USD = 18.429 IDR (frankfurter.app)  ");
    assert!(state.running);
}

#[test]
fn model_error_backs_off_exponentially_with_jitter_then_gives_up() {
    let mut state = running_state();
    let now = Instant::now();
    for base_secs in [2, 4, 8] {
        let effect = apply_reply(&mut state, Err(UNREACHABLE.into()), now, &NullUi);
        assert_eq!(effect, ReplyEffect::Scheduled);
        let wait = state.pending_at.unwrap() - now;
        assert!(wait >= Duration::from_secs(base_secs));
        assert!(wait <= Duration::from_secs(base_secs) * 3 / 2);
    }
    let last = apply_reply(&mut state, Err(UNREACHABLE.into()), now, &NullUi);
    assert_eq!(last, ReplyEffect::ModelGaveUp(UNREACHABLE.into()));
}

#[test]
fn success_resets_model_retries() {
    let mut state = running_state();
    let now = Instant::now();
    apply_reply(&mut state, Err(UNREACHABLE.into()), now, &NullUi);
    apply_reply(&mut state, Ok(reply_with_calls(&["click"])), now, &NullUi);
    assert_eq!(state.model_retries, 0);
}

#[test]
fn unauthorized_error_records_bad_model_label() {
    let mut state = running_state();
    let error = "All models failed — Qwen: 401 Invalid API Key";
    apply_reply(&mut state, Err(error.into()), Instant::now(), &NullUi);
    apply_reply(&mut state, Err(error.into()), Instant::now(), &NullUi);
    assert_eq!(state.bad_models, ["Qwen"]);
}
