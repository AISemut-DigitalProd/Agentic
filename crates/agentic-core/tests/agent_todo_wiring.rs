#![allow(dead_code)]

#[path = "support/builtin_harness.rs"]
mod builtin_harness;
#[path = "support/recording_ui.rs"]
mod recording_ui;
#[path = "support/replies.rs"]
mod replies;
#[path = "support/stub_ports.rs"]
mod stub_ports;
#[path = "support/stub_runtime.rs"]
mod stub_runtime;

use agentic_core::agent::Question;
use agentic_core::llm::ChatReply;
use agentic_core::todo::{TODO_INJECTION_HEADER, TodoStatus};
use builtin_harness::run;
use replies::reply_with_call;
use serde_json::{Value, json};
use stub_ports::tool_contents;

const TICKS: usize = 12;
const LONG_TICKS: usize = 120;
const NOTE_CALLS: usize = 16;

fn write_call(todos: Value, merge: bool) -> ChatReply {
    reply_with_call(
        "todo",
        json!({"op": "write", "todos": todos, "merge": merge}),
    )
}

fn parsed(content: &str) -> Value {
    serde_json::from_str(content).unwrap()
}

#[test]
fn todo_write_returns_a_revisioned_list() {
    let first = write_call(
        json!([{"id": "1", "content": "Cari harga", "status": "in_progress"}]),
        false,
    );
    let merged = write_call(
        json!([{"id": "1", "content": "Cari harga", "status": "completed"}]),
        true,
    );
    let (rt, _, _) = run(vec![first, merged], TICKS);
    let results: Vec<Value> = tool_contents(&rt).iter().map(|c| parsed(c)).collect();
    assert_eq!(results[0]["revision"], 1);
    assert_eq!(results[1]["revision"], 2);
    assert_eq!(results[1]["summary"]["completed"], 1);
    assert_eq!(rt.state.todos.items()[0].status, TodoStatus::Completed);
}

#[test]
fn legacy_todo_ops_are_mirrored_into_the_store() {
    let replies = vec![
        reply_with_call("todo", json!({"op": "add", "text": "Cek harga"})),
        reply_with_call("todo", json!({"op": "done", "index": 0})),
    ];
    let (rt, _, _) = run(replies, TICKS);
    let items = rt.state.todos.items();
    assert_eq!(items.len(), 1);
    assert_eq!(items[0].status, TodoStatus::Completed);
    assert_eq!(rt.state.todos.revision(), 2);
}

#[test]
fn listing_shows_store_items_written_without_milestones() {
    let write = write_call(
        json!([{"id": "a", "content": "Satu", "status": "pending"}]),
        false,
    );
    let list = reply_with_call("todo", json!({"op": "list"}));
    let (rt, _, _) = run(vec![write, list], TICKS);
    let listed = parsed(tool_contents(&rt).last().unwrap());
    assert_eq!(listed["todos"][0]["id"], "a");
}

#[test]
fn active_todos_are_reinjected_after_history_compression() {
    let mut replies = vec![write_call(
        json!([{"id": "1", "content": "Selesaikan laporan", "status": "in_progress"}]),
        false,
    )];
    replies
        .extend((0..NOTE_CALLS).map(|i| reply_with_call("note", json!({"fact": format!("f{i}")}))));
    let (rt, _, _) = run(replies, LONG_TICKS);
    let injected: Vec<&Value> = rt
        .state
        .messages
        .iter()
        .filter(|message| {
            message["content"]
                .as_str()
                .is_some_and(|text| text.starts_with(TODO_INJECTION_HEADER))
        })
        .collect();
    assert_eq!(injected.len(), 1);
    assert!(
        injected[0]["content"]
            .as_str()
            .unwrap()
            .contains("Selesaikan laporan")
    );
}

#[test]
fn choice_questions_answer_in_the_clarify_structure() {
    let question = Question::from_action(&json!({
        "question": "Warna?",
        "choices": ["Biru", {"label": "Merah", "description": "hangat"}]
    }))
    .unwrap();
    assert_eq!(question.choices, ["Biru", "Merah"]);
    let message = question.answer_message("Merah");
    let body = message.strip_prefix("User answer: ").unwrap();
    let result = parsed(body);
    assert_eq!(result["responses"][0]["user_response"], "Merah");
    assert_eq!(
        result["responses"][0]["choices_offered"],
        json!(["Biru", "Merah"])
    );
}

#[test]
fn open_questions_keep_the_plain_answer_format() {
    let question = Question::from_action(&json!({"question": "Kenapa?"})).unwrap();
    assert_eq!(question.answer_message("karena"), "User answer: karena");
}
