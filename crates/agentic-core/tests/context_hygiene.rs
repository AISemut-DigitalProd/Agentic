use agentic_core::agent::ObservationStore;
use agentic_core::context::hygiene::{
    HISTORY_BUDGET_CHARS, NEAR_TOKEN_LIMIT_CHARS, compact_page_observations, compress_history,
    deterministic_summary, estimate_messages_chars, near_token_limit,
};
use serde_json::{Value, json};

fn text(role: &str, content: &str) -> Value {
    json!({"role": role, "content": content})
}

#[test]
fn compact_page_observations_keeps_newest_and_stores_older() {
    let fenced = |url: &str| {
        format!("<untrusted_page>\nPage context: {{\"url\":\"{url}\"}}\n</untrusted_page>")
    };
    let mut messages = vec![
        text("user", &fenced("https://a.test")),
        text("user", "Page context: {\"title\":\"b\"}"),
        text("user", "plain note"),
        text("user", &fenced("https://c.test")),
    ];
    let mut store = ObservationStore::default();
    compact_page_observations(&mut messages, &mut store, 1);
    assert_eq!(
        messages[0]["content"],
        "[obs#2] Old page context (https://a.test) summarized. Call recall_observation(id=\"obs#2\") if needed."
    );
    assert_eq!(
        messages[1]["content"],
        "[obs#1] Old page context summarized. Call recall_observation(id=\"obs#1\") if needed."
    );
    assert_eq!(messages[2]["content"], "plain note");
    assert!(messages[3]["content"].as_str().unwrap().contains("c.test"));
    assert_eq!(store.get("obs#2"), Some("{\"url\":\"https://a.test\"}"));
}

fn long_history(turns: usize) -> Vec<Value> {
    let mut messages = vec![text("system", "SYS"), text("user", "TASK")];
    for i in 0..turns {
        messages.push(json!({"role": "assistant", "content": null, "tool_calls": [
            {"id": format!("c{i}"), "type": "function", "function": {"name": "click", "arguments": "{}"}}
        ]}));
        messages.push(json!({"role": "tool", "tool_call_id": format!("c{i}"), "content": format!("clicked {i}")}));
    }
    messages
}

#[test]
fn compress_history_keeps_head_summary_and_whole_tool_pairs() {
    let mut messages = long_history(10);
    assert!(compress_history(&mut messages, 9, None));
    assert_eq!(messages[0]["content"], "SYS");
    assert_eq!(messages[1]["content"], "TASK");
    let summary = messages[2]["content"].as_str().unwrap();
    assert!(summary.starts_with("[Previous progress summary]\n- Tool: click\n  -> clicked 0"));
    assert_eq!(messages[3]["role"], "assistant");
    assert_eq!(messages.len(), 3 + 10);
}

#[test]
fn compress_history_skips_short_conversations() {
    let mut messages = long_history(3);
    assert!(!compress_history(&mut messages, 10, None));
    assert_eq!(messages.len(), 8);
}

#[test]
fn summary_skips_page_contexts_and_has_fallback() {
    let middle = vec![
        text("user", "[obs#1] stub"),
        text("user", "Page context: {}"),
    ];
    assert_eq!(
        deterministic_summary(&middle),
        "Earlier steps have been executed."
    );
    let middle = vec![text("user", "Hasil aksi click: ok")];
    assert_eq!(
        deterministic_summary(&middle),
        "- Result/Info: Hasil aksi click: ok"
    );
}

#[test]
fn near_token_limit_triggers_above_26000_chars() {
    let small = vec![text("user", &"a".repeat(NEAR_TOKEN_LIMIT_CHARS))];
    assert!(!near_token_limit(&small));
    let big = vec![text("user", &"a".repeat(NEAR_TOKEN_LIMIT_CHARS + 1))];
    assert!(near_token_limit(&big));
    let compressible = vec![text("user", &"a".repeat(HISTORY_BUDGET_CHARS + 1))];
    assert!(!near_token_limit(&compressible));
    let image =
        vec![json!({"role": "user", "content": [{"type": "text", "text": "x".repeat(50_000)}]})];
    assert_eq!(estimate_messages_chars(&image), 12_000);
}

#[test]
fn near_token_limit_ignores_the_system_prompt() {
    let messages = vec![
        text("system", &"s".repeat(NEAR_TOKEN_LIMIT_CHARS * 2)),
        text("user", "hi"),
    ];
    assert!(!near_token_limit(&messages));
}
