use agentic_core::llm::{
    ModelSpec, UsageCounts, build_payload, wants_cache_marks, with_cache_marks,
    with_tool_cache_mark,
};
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

#[test]
fn cache_marks_cover_tools_and_tool_loop_before_runtime_tail() {
    let messages = vec![
        json!({"role": "system", "content": "STABLE"}),
        json!({"role": "user", "content": "task"}),
        json!({"role": "assistant", "content": null, "tool_calls": [{"id": "1"}]}),
        json!({"role": "tool", "tool_call_id": "1", "content": "tool output"}),
        json!({"role": "user", "content": "=== RUNTIME NOTE (NOT A USER MESSAGE) ===\nstep 2"}),
        json!({"role": "user", "content": "<untrusted_page>Page context: {}</untrusted_page>"}),
    ];
    let tools = vec![
        json!({"type": "function", "function": {"name": "click"}}),
        json!({"type": "function", "function": {"name": "done"}}),
    ];
    let payload = build_payload(&spec("claude-sonnet-4"), &messages, &tools, false, None);
    assert_eq!(payload["messages"][0]["content"][0]["cache_control"]["type"], EPHEMERAL);
    assert_eq!(payload["messages"][3]["content"][0]["cache_control"]["type"], EPHEMERAL);
    assert!(payload["messages"][4]["content"].is_string());
    assert!(payload["messages"][5]["content"].is_string());
    assert!(payload["tools"][0].get("cache_control").is_none());
    assert_eq!(payload["tools"][1]["cache_control"]["type"], EPHEMERAL);
    assert_eq!(with_tool_cache_mark(&tools).len(), 2);
}

#[test]
fn usage_counts_capture_deepseek_prompt_cache_hit_tokens() {
    let usage = json!({
        "prompt_tokens": 5000,
        "completion_tokens": 300,
        "prompt_cache_hit_tokens": 4200
    });
    let counts = UsageCounts::from_usage(&usage);
    assert_eq!(counts.input, 5000);
    assert_eq!(counts.output, 300);
    assert_eq!(counts.cached, 4200);
}
