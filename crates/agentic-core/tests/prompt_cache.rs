use agentic_core::llm::{ModelSpec, build_payload, wants_cache_marks, with_cache_marks};
use agentic_core::prompt::{PromptContext, build_runtime_note, build_stable_system_prompt};
use serde_json::{Value, json};

const EPHEMERAL: &str = "ephemeral";

fn spec(model: &str) -> ModelSpec {
    ModelSpec {
        label: "test".into(),
        base_url: "https://example.test/v1".into(),
        model: model.into(),
        ..ModelSpec::default()
    }
}

fn conversation() -> Vec<Value> {
    vec![
        json!({"role": "system", "content": "STABLE"}),
        json!({"role": "user", "content": "task"}),
        json!({"role": "assistant", "content": "ok"}),
        json!({"role": "user", "content": [{"type": "text", "text": "page"}]}),
        json!({"role": "user", "content": "runtime note"}),
    ]
}

fn note_context(step: u32) -> PromptContext<'static> {
    PromptContext {
        base_prompt: "",
        current_url: "https://example.test",
        current_time: "",
        current_step: step,
        soft_step_limit: 0,
        cycle: 1,
        milestones: &[],
        handoff_block: "",
        extra_context: "",
        near_token_limit: false,
    }
}

#[test]
fn only_claude_models_get_cache_marks() {
    assert!(wants_cache_marks(&spec("anthropic/claude-sonnet-5-5")));
    assert!(!wants_cache_marks(&spec("gpt-5")));
    assert!(!wants_cache_marks(&spec("deepseek-chat")));
}

#[test]
fn system_and_last_history_user_message_are_marked() {
    let marked = with_cache_marks(&conversation());
    assert_eq!(marked[0]["content"][0]["text"], "STABLE");
    assert_eq!(marked[0]["content"][0]["cache_control"]["type"], EPHEMERAL);
    assert_eq!(marked[3]["content"][0]["cache_control"]["type"], EPHEMERAL);
    assert!(marked[1]["content"].is_string());
    assert_eq!(marked[4]["content"], "runtime note");
}

#[test]
fn payload_marks_claude_and_leaves_others_untouched() {
    let messages = conversation();
    let claude = build_payload(&spec("claude-opus-5-5"), &messages, &[], false, None);
    assert!(claude["messages"][0]["content"].is_array());
    let openai = build_payload(&spec("gpt-5"), &messages, &[], false, None);
    assert_eq!(openai["messages"], json!(messages));
}

#[test]
fn stable_prompt_does_not_change_between_steps() {
    let first = build_stable_system_prompt("BASE", " KNOWLEDGE ");
    let second = build_stable_system_prompt("BASE", " KNOWLEDGE ");
    assert_eq!(first, second);
    assert_eq!(first, "BASE\n\nKNOWLEDGE");
    assert!(!first.contains("RUNTIME STATE"));
}

#[test]
fn runtime_note_carries_the_changing_state() {
    let note = build_runtime_note(&note_context(4));
    assert!(note.contains("=== RUNTIME STATE ==="));
    assert!(note.contains("4/∞"));
    assert!(note.contains("https://example.test"));
    assert_ne!(note, build_runtime_note(&note_context(5)));
}
