use agentic_core::cli_agents::{extract_message_text, format_prompt};
use serde_json::json;

#[test]
fn single_user_message_is_unprefixed() {
    let messages = vec![json!({"role": "user", "content": "hello"})];
    assert_eq!(format_prompt(&messages), "hello");
}

#[test]
fn conversation_keeps_role_prefixes() {
    let messages = vec![
        json!({"role": "user", "content": "a"}),
        json!({"role": "assistant", "content": "b"}),
    ];
    assert_eq!(format_prompt(&messages), "User: a\n\nAssistant: b");
}

#[test]
fn system_text_becomes_header_and_is_truncated() {
    let long = "z".repeat(2000);
    let messages = vec![
        json!({"role": "system", "content": long}),
        json!({"role": "user", "content": "go"}),
    ];
    let prompt = format_prompt(&messages);
    assert!(prompt.starts_with("[System instructions]\n"));
    assert!(prompt.ends_with("\n\ngo"));
    assert_eq!(prompt.matches('z').count(), 1500);
}

#[test]
fn only_last_eight_turns_are_kept() {
    let messages: Vec<_> = (0..12)
        .map(|index| json!({"role": "user", "content": format!("m{index}")}))
        .collect();
    let prompt = format_prompt(&messages);
    assert!(!prompt.contains("m3"));
    assert!(prompt.contains("m4"));
    assert!(prompt.contains("m11"));
}

#[test]
fn extracts_text_parts_from_arrays() {
    let content = json!([{"type": "text", "text": "x"}, {"type": "image"}, {"text": "y"}]);
    assert_eq!(extract_message_text(&content), "x\ny");
}
