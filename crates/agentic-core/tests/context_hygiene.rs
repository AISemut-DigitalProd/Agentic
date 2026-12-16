use agentic_core::agent::ObservationStore;
use agentic_core::context::hygiene::{
    NEAR_TOKEN_LIMIT_CHARS, compact_page_observations, compress_history, compress_messages,
    deterministic_summary, estimate_messages_chars, near_token_limit, prune_visual_context,
};
use serde_json::{Value, json};

fn image_message(hint: &str) -> Value {
    json!({"role": "user", "content": [
        {"type": "text", "text": hint},
        {"type": "image_url", "image_url": {"url": "data:image/jpeg;base64,AAAA"}}
    ]})
}

fn text(role: &str, content: &str) -> Value {
    json!({"role": role, "content": content})
}

#[test]
fn prune_keeps_four_newest_screenshots() {
    let mut messages: Vec<Value> = (0..6)
        .map(|i| image_message(&format!("shot {i}")))
        .collect();
    messages.push(json!({"role": "user", "content": [{"type": "image_url", "image_url": {}}]}));
    prune_visual_context(&mut messages, 4);
    assert_eq!(
        messages[0]["content"],
        "[Visual snapshot lama dikompres untuk hemat token] shot 0"
    );
    assert_eq!(
        messages[2]["content"],
        "[Visual snapshot lama dikompres untuk hemat token] shot 2"
    );
    assert!(messages[3]["content"].is_array());
    assert!(messages[6]["content"].is_array());
}

#[test]
fn prune_without_text_uses_generic_stub() {
    let bare = json!({"role": "user", "content": [{"type": "image_url", "image_url": {}}]});
    let mut messages = vec![bare.clone(), bare];
    prune_visual_context(&mut messages, 1);
    assert_eq!(
        messages[0]["content"],
        "[Old visual snapshot compressed to save tokens — use the latest DOM and screenshot]"
    );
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
        "[obs#2] Page context lama (https://a.test) diringkas. Panggil recall_observation(id=\"obs#2\") jika butuh."
    );
    assert_eq!(
        messages[1]["content"],
        "[obs#1] Page context lama diringkas. Panggil recall_observation(id=\"obs#1\") jika butuh."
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
    assert!(summary.starts_with("[Ringkasan progres sebelumnya]\n- Tool: click\n  -> clicked 0"));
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
        "Langkah-langkah sebelumnya telah dijalankan."
    );
    let middle = vec![text("user", "Hasil aksi click: ok")];
    assert_eq!(
        deterministic_summary(&middle),
        "- Hasil/Info: Hasil aksi click: ok"
    );
}

#[test]
fn near_token_limit_triggers_above_26000_chars() {
    let small = vec![text("user", &"a".repeat(NEAR_TOKEN_LIMIT_CHARS))];
    assert!(!near_token_limit(&small));
    let big = vec![text("user", &"a".repeat(NEAR_TOKEN_LIMIT_CHARS + 1))];
    assert!(near_token_limit(&big));
    let image =
        vec![json!({"role": "user", "content": [{"type": "text", "text": "x".repeat(50_000)}]})];
    assert_eq!(estimate_messages_chars(&image), 12_000);
}

#[test]
fn compress_messages_trims_only_older_turns() {
    let mut messages = vec![text("system", &"s".repeat(2000))];
    messages.push(text("user", &"o".repeat(1500)));
    messages.push(text("user", "see data:image/png;base64,AAA"));
    messages.push(image_message("old shot"));
    for i in 0..14 {
        messages.push(text("tool", &format!("{i}{}", "r".repeat(1500))));
    }
    let out = compress_messages(messages);
    assert_eq!(out[0]["content"].as_str().unwrap().len(), 2000);
    assert!(
        out[1]["content"]
            .as_str()
            .unwrap()
            .ends_with("… [older context trimmed]")
    );
    assert_eq!(out[2]["content"], "[older image omitted to save tokens]");
    assert_eq!(out[3]["content"].as_array().unwrap().len(), 1);
    assert_eq!(out[4]["content"].as_str().unwrap().len(), 1501);
}
