#[path = "support/null_ui.rs"]
mod null_ui;

use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::mpsc::channel;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use agentic_core::agent::{
    ActionExecutor, ActionOutcome, AgentRuntime, LlmPort, ReplySlot, fill_slot,
};
use agentic_core::approval::Approvals;
use agentic_core::llm::{ChatReply, INVALID_ARGUMENTS_KEY, parse_message_tool_calls};
use null_ui::NullUi;
use serde_json::{Value, json};

const TICKS: u32 = 10;
const TICK_GAP: Duration = Duration::from_secs(4);
const TRUNCATED_ARGUMENTS: &str = "{\"ref\": \"e1";
const RESEND_HINT: &str = "were not valid JSON";

struct CountingExecutor(Arc<Mutex<u32>>);

impl ActionExecutor for CountingExecutor {
    fn execute(&mut self, _action: &Value) -> ActionOutcome {
        *self.0.lock().unwrap() += 1;
        ActionOutcome::Continue {
            observation: "clicked".into(),
        }
    }
}

#[derive(Default)]
struct BrokenThenDone(AtomicU32);

impl LlmPort for BrokenThenDone {
    fn start(&self, _messages: Vec<Value>, sink: ReplySlot) {
        let first = self.0.fetch_add(1, Ordering::SeqCst) == 0;
        let (name, raw) = if first {
            ("click", TRUNCATED_ARGUMENTS)
        } else {
            ("done", "{\"summary\": \"ok\"}")
        };
        let message =
            json!({"tool_calls": [{"id": "call_1", "function": {"name": name, "arguments": raw}}]});
        let reply = ChatReply {
            tool_calls: parse_message_tool_calls(&message),
            used_native_tools: true,
            ..Default::default()
        };
        fill_slot(&sink, Ok(reply));
    }
}

#[test]
fn blank_arguments_mean_no_arguments() {
    let message = json!({"tool_calls": [{"function": {"name": "done", "arguments": " "}}]});
    assert_eq!(parse_message_tool_calls(&message)[0].arguments, json!({}));
}

#[test]
fn truncated_arguments_are_flagged_instead_of_emptied() {
    let message =
        json!({"tool_calls": [{"function": {"name": "click", "arguments": TRUNCATED_ARGUMENTS}}]});
    let arguments = &parse_message_tool_calls(&message)[0].arguments;
    assert!(arguments[INVALID_ARGUMENTS_KEY].is_string());
}

#[test]
fn malformed_call_is_not_executed_and_the_model_is_told_why() {
    let clicks = Arc::new(Mutex::new(0));
    let (_sender, receiver) = channel();
    let approvals = Approvals {
        auto_allow: true,
        ..Approvals::default()
    };
    let executor = CountingExecutor(Arc::clone(&clicks));
    let mut rt = AgentRuntime::new(executor, BrokenThenDone::default(), NullUi, receiver)
        .with_approvals(approvals);
    let mut now = Instant::now();
    rt.start("SYS", "task", now);
    for _ in 0..TICKS {
        now += TICK_GAP;
        rt.tick(now);
    }
    assert_eq!(*clicks.lock().unwrap(), 0);
    let told = rt
        .state
        .messages
        .iter()
        .filter_map(|m| m["content"].as_str())
        .any(|text| text.contains(RESEND_HINT));
    assert!(told);
    assert!(!rt.state.running);
}
