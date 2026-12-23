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

use std::time::Instant;

use agentic_core::threads::{AgentThread, ThreadStore};
use agentic_core::todo::{TodoSnapshot, TodoStatus};
use builtin_harness::run;
use replies::reply_with_call;
use serde_json::json;
use tempfile::tempdir;

const TICKS: usize = 12;
const SECOND_TURN: &str = "turn two";

fn written_list() -> Vec<agentic_core::llm::ChatReply> {
    vec![reply_with_call(
        "todo",
        json!({"op": "write", "todos": [
            {"id": "1", "content": "Cari harga", "status": "in_progress"},
            {"id": "2", "content": "Bandingkan", "status": "pending"}
        ]}),
    )]
}

#[test]
fn todos_survive_a_new_user_turn() {
    let (mut rt, _, _) = run(written_list(), TICKS);
    assert_eq!(rt.state.todos.items().len(), 2);
    rt.start("SYS", SECOND_TURN, Instant::now());
    assert_eq!(rt.state.todos.items().len(), 2);
    assert_eq!(rt.state.todos.items()[0].status, TodoStatus::InProgress);
    assert_eq!(rt.state.todos.revision(), 1);
}

#[test]
fn todos_survive_stopping_a_run() {
    let (mut rt, _, _) = run(written_list(), TICKS);
    rt.stop();
    assert_eq!(rt.thread_todos().todos.len(), 2);
}

#[test]
fn a_new_thread_clears_the_todos() {
    let (mut rt, _, _) = run(written_list(), TICKS);
    rt.reset_conversation();
    assert!(rt.thread_todos().todos.is_empty());
    assert_eq!(rt.thread_todos().revision, 0);
}

#[test]
fn todos_round_trip_with_the_saved_thread() {
    let (rt, _, _) = run(written_list(), TICKS);
    let snapshot = rt.thread_todos();
    let dir = tempdir().unwrap();
    let store = ThreadStore::at(dir.path().to_path_buf());
    let thread = AgentThread {
        id: "t1".into(),
        todos: snapshot.todos.clone(),
        todo_revision: snapshot.revision,
        ..AgentThread::default()
    };
    store.save(&thread).unwrap();
    let loaded = store.load("t1").unwrap();
    let (mut fresh, _, _) = run(vec![], 0);
    fresh.restore_todos(TodoSnapshot {
        todos: loaded.todos,
        revision: loaded.todo_revision,
    });
    assert_eq!(fresh.thread_todos(), snapshot);
}

#[test]
fn legacy_threads_without_todos_load_empty() {
    let dir = tempdir().unwrap();
    let store = ThreadStore::at(dir.path().to_path_buf());
    std::fs::write(
        dir.path().join("old.json"),
        r#"{"id":"old","title":"t","createdAt":1,"updatedAt":2,"logs":[],"outputs":[],"messages":[]}"#,
    )
    .unwrap();
    let loaded = store.load("old").unwrap();
    assert!(loaded.todos.is_empty());
    assert_eq!(loaded.todo_revision, 0);
}
