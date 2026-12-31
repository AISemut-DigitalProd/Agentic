#[path = "support/recording_ui.rs"]
mod recording_ui;
#[path = "support/review_llm.rs"]
mod review_llm;
#[path = "support/stub_ports.rs"]
mod stub_ports;

use agentic_core::agent::fill_slot;
use agentic_core::context::hygiene::{
    COMPACT_WINDOW_PERCENT, estimate_history_tokens, exceeds_context_share,
    needs_history_compression,
};
use agentic_core::llm::ChatReply;
use agentic_core::ui_text::SUMMARY_STARTED_LOG;
use review_llm::{ReviewRuntime, started_runtime_with_window};
use serde_json::{Value, json};

const FEW_MESSAGES: usize = 16;
const MESSAGE_CHARS: usize = 2_000;
const SMALL_WINDOW: u32 = 8_000;
const HUGE_WINDOW: u32 = 1_000_000;
const SUMMARY_TEXT: &str = "decisions so far";

fn conversation(count: usize) -> Vec<Value> {
    let mut messages = vec![
        json!({"role": "system", "content": "sys"}),
        json!({"role": "user", "content": "task"}),
    ];
    for index in 0..count {
        let role = if index % 2 == 0 { "assistant" } else { "user" };
        messages.push(json!({"role": role, "content": "x".repeat(MESSAGE_CHARS)}));
    }
    messages
}

fn runtime_with_history(window: u32, count: usize) -> (ReviewRuntime, review_llm::ReviewLlm) {
    let (mut rt, _ui, llm) = started_runtime_with_window(window, |rt| rt);
    rt.state.messages = conversation(count);
    (rt, llm)
}

#[test]
fn estimate_counts_four_chars_per_token_without_the_system_prompt() {
    let messages = conversation(FEW_MESSAGES);
    assert_eq!(
        estimate_history_tokens(&messages),
        (FEW_MESSAGES * MESSAGE_CHARS + "task".len()) / 4
    );
}

#[test]
fn known_window_compacts_once_history_passes_its_share() {
    let messages = conversation(FEW_MESSAGES);
    let tokens = estimate_history_tokens(&messages) as u32;
    assert!(!exceeds_context_share(&messages, 0));
    assert!(exceeds_context_share(&messages, SMALL_WINDOW));
    assert!(needs_history_compression(&messages, SMALL_WINDOW));
    assert!(!needs_history_compression(&messages, HUGE_WINDOW));
    let borderline = tokens * 100 / COMPACT_WINDOW_PERCENT as u32;
    assert!(exceeds_context_share(&messages, borderline - 1));
    assert!(!exceeds_context_share(&messages, borderline + 1));
}

#[test]
fn unknown_window_falls_back_to_the_fixed_thresholds() {
    let few = conversation(FEW_MESSAGES);
    assert!(!needs_history_compression(&few, 0));
    let many = conversation(70);
    assert!(needs_history_compression(&many, 0));
    assert!(needs_history_compression(&many, HUGE_WINDOW));
}

#[test]
fn manual_compaction_requests_a_summary_below_every_threshold() {
    let (mut rt, llm) = runtime_with_history(HUGE_WINDOW, FEW_MESSAGES);
    assert!(rt.compact_now());
    assert_eq!(llm.request_count(), 1);
    assert!(rt.state.pending_summary.is_some());
}

#[test]
fn manual_compaction_applies_the_summary_on_the_next_tick() {
    let (mut rt, llm) = runtime_with_history(HUGE_WINDOW, FEW_MESSAGES);
    let before = rt.state.messages.len();
    assert!(rt.compact_now());
    let reply = ChatReply {
        content: SUMMARY_TEXT.into(),
        ..Default::default()
    };
    fill_slot(&llm.last_request().1, Ok(reply));
    review_llm::tick_at_step(&mut rt, 1);
    assert!(rt.state.messages.len() < before);
    assert!(rt.state.messages.iter().any(|m| {
        m["content"]
            .as_str()
            .is_some_and(|t| t.contains(SUMMARY_TEXT))
    }));
}

#[test]
fn manual_compaction_reports_when_history_is_too_short() {
    let (mut rt, ui, llm) = started_runtime_with_window(HUGE_WINDOW, |rt| rt);
    assert!(!rt.compact_now());
    assert_eq!(llm.request_count(), 0);
    assert!(
        ui.lines()
            .iter()
            .any(|line| line.contains("not long enough"))
    );
    assert!(!ui.lines().iter().any(|line| line == SUMMARY_STARTED_LOG));
}

#[test]
fn manual_compaction_refuses_while_a_summary_is_pending() {
    let (mut rt, llm) = runtime_with_history(HUGE_WINDOW, FEW_MESSAGES);
    assert!(rt.compact_now());
    assert!(!rt.compact_now());
    assert_eq!(llm.request_count(), 1);
}

#[test]
fn small_window_triggers_automatic_summary_on_tick() {
    let (mut rt, llm) = runtime_with_history(SMALL_WINDOW, FEW_MESSAGES);
    review_llm::tick_at_step(&mut rt, 1);
    assert_eq!(llm.request_count(), 1);
}

#[test]
fn unknown_window_does_not_trigger_automatic_summary_on_tick() {
    let (mut rt, llm) = runtime_with_history(0, FEW_MESSAGES);
    review_llm::tick_at_step(&mut rt, 1);
    assert_eq!(llm.request_count(), 0);
}
