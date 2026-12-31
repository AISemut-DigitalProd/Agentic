use std::io::Write;

use agentic_core::safety::redact_secrets;
use serde_json::{Value, json};

const INPUT_CHARS: usize = 300;
const SUMMARY_CHARS: usize = 200;
const ELLIPSIS: &str = "...";
const TOOL_CALLS_KEY: &str = "tool_calls";
const TOOL_ROLE: &str = "tool";
const ASSISTANT_ROLE: &str = "assistant";

pub struct EventStream<W: Write> {
    out: W,
    seen: usize,
    step: Option<u32>,
}

fn clipped(text: &str, limit: usize) -> String {
    let flat = redact_secrets(text)
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    if flat.chars().count() <= limit {
        return flat;
    }
    let head: String = flat.chars().take(limit).collect();
    format!("{head}{ELLIPSIS}")
}

fn call_event(call: &Value) -> Value {
    let arguments = &call["function"]["arguments"];
    let input = match arguments.as_str() {
        Some(text) => text.to_string(),
        None => arguments.to_string(),
    };
    json!({
        "type": "tool",
        "id": call["id"],
        "name": call["function"]["name"],
        "input": clipped(&input, INPUT_CHARS),
    })
}

fn result_event(message: &Value) -> Value {
    json!({
        "type": "tool_result",
        "id": message["tool_call_id"],
        "name": message["name"],
        "summary": clipped(message["content"].as_str().unwrap_or_default(), SUMMARY_CHARS),
    })
}

fn message_events(message: &Value) -> Vec<Value> {
    match message["role"].as_str() {
        Some(TOOL_ROLE) => vec![result_event(message)],
        Some(ASSISTANT_ROLE) => message[TOOL_CALLS_KEY]
            .as_array()
            .map(|calls| calls.iter().map(call_event).collect())
            .unwrap_or_default(),
        _ => Vec::new(),
    }
}

impl<W: Write> EventStream<W> {
    pub fn new(out: W, already_seen: usize) -> Self {
        Self {
            out,
            seen: already_seen,
            step: None,
        }
    }

    pub fn emit_new(&mut self, messages: &[Value], step: u32) {
        if self.step != Some(step) {
            self.step = Some(step);
            self.write(&json!({"type": "step", "step": step}));
        }
        self.seen = self.seen.min(messages.len());
        for message in &messages[self.seen..] {
            for event in message_events(message) {
                self.write(&event);
            }
        }
        self.seen = messages.len();
    }

    fn write(&mut self, event: &Value) {
        let _ = writeln!(self.out, "{event}");
        let _ = self.out.flush();
    }
}
