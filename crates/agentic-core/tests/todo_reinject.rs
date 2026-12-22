use agentic_core::context::hygiene::{SUMMARY_HEADER, compress_history};
use agentic_core::todo::{TODO_INJECTION_HEADER, TodoStore, reinject_todos};
use serde_json::{Value, json};

const KEEP_TAIL: usize = 4;
const LONG_HISTORY: usize = 30;

fn store_with(status: &str) -> TodoStore {
    let mut store = TodoStore::new();
    store
        .write_from_args(&json!({ "todos": [{ "id": "1", "content": "task", "status": status }] }));
    store
}

fn long_history() -> Vec<Value> {
    let mut messages = vec![
        json!({ "role": "system", "content": "sys" }),
        json!({ "role": "user", "content": "tugas" }),
    ];
    for turn in 0..LONG_HISTORY {
        messages.push(json!({ "role": "assistant", "content": format!("a{turn}") }));
        messages.push(json!({ "role": "user", "content": format!("u{turn}") }));
    }
    messages
}

#[test]
fn todos_survive_history_compression_once() {
    let store = store_with("in_progress");
    let mut messages = long_history();
    assert!(compress_history(&mut messages, KEEP_TAIL, Some("ringkas")));
    assert!(reinject_todos(&mut messages, &store));
    assert!(reinject_todos(&mut messages, &store));
    let injected = messages
        .iter()
        .filter(|message| {
            message["content"]
                .as_str()
                .is_some_and(|text| text.starts_with(TODO_INJECTION_HEADER))
        })
        .count();
    assert_eq!(injected, 1);
    assert!(messages.iter().any(|message| {
        message["content"]
            .as_str()
            .is_some_and(|text| text.starts_with(SUMMARY_HEADER))
    }));
}

#[test]
fn nothing_injected_without_active_items() {
    let mut messages = long_history();
    let before = messages.len();
    assert!(!reinject_todos(&mut messages, &store_with("completed")));
    assert_eq!(messages.len(), before);
}
