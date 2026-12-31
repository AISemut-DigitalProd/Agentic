use serde_json::{Value, json};

use crate::run_outcome::build_stream_final;
use crate::stream_events::EventStream;

const SECRET: &str = "sk-abcdefghijklmnopqrstuvwxyz123456";

fn lines(out: Vec<u8>) -> Vec<Value> {
    String::from_utf8(out)
        .unwrap()
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect()
}

fn conversation() -> Vec<Value> {
    vec![
        json!({"role": "system", "content": "SYS"}),
        json!({"role": "assistant", "tool_calls": [
            {"id": "c1", "function": {"name": "read_file", "arguments": "{\"path\": \"a.txt\"}"}}
        ]}),
        json!({"role": "tool", "tool_call_id": "c1", "name": "read_file", "content": "line one\nline two"}),
    ]
}

#[test]
fn emits_step_tool_and_tool_result_events_as_ndjson() {
    let mut out = Vec::new();
    EventStream::new(&mut out, 1).emit_new(&conversation(), 2);
    let events = lines(out);
    assert_eq!(events[0], json!({"type": "step", "step": 2}));
    assert_eq!(events[1]["type"], "tool");
    assert_eq!(events[1]["name"], "read_file");
    assert_eq!(events[2]["type"], "tool_result");
    assert_eq!(events[2]["summary"], "line one line two");
}

#[test]
fn already_seen_messages_and_repeated_steps_are_not_emitted_again() {
    let mut out = Vec::new();
    let mut stream = EventStream::new(&mut out, 0);
    stream.emit_new(&conversation(), 1);
    stream.emit_new(&conversation(), 1);
    assert_eq!(lines(out).len(), 3);
}

#[test]
fn shrunk_history_does_not_panic_and_resumes_from_the_end() {
    let mut out = Vec::new();
    let mut stream = EventStream::new(&mut out, 0);
    stream.emit_new(&conversation(), 1);
    stream.emit_new(&conversation()[..1], 1);
    stream.emit_new(&conversation(), 1);
    assert_eq!(lines(out).len(), 5);
}

#[test]
fn secrets_and_long_results_are_trimmed() {
    let mut messages = conversation();
    messages[2]["content"] = json!(format!("{SECRET} {}", "x".repeat(500)));
    let mut out = Vec::new();
    EventStream::new(&mut out, 1).emit_new(&messages, 1);
    let events = lines(out);
    let summary = events[2]["summary"].as_str().unwrap();
    assert!(!summary.contains(SECRET));
    assert!(summary.ends_with("..."));
}

#[test]
fn final_event_carries_status_answer_and_exit_code() {
    let report = build_stream_final(Ok("all done".into()));
    let event: Value = serde_json::from_str(report.stdout.as_deref().unwrap()).unwrap();
    assert_eq!(
        event,
        json!({"type": "final", "status": "success", "answer": "all done", "exit_code": 0})
    );
    let failed = build_stream_final(Err("the agent needs input: which file?".into()));
    assert_eq!(failed.exit_code, 2);
    assert!(failed.stderr.is_none());
}
