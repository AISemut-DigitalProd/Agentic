#[path = "support/null_ui.rs"]
mod null_ui;

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::channel;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use agentic_core::agent::{
    ActionExecutor, ActionOutcome, AgentRuntime, LlmPort, ReplySlot, fill_slot,
};
use agentic_core::approval::Approvals;
use agentic_core::llm::{ChatReply, parse_message_tool_calls};
use null_ui::NullUi;
use serde_json::{Value, json};

const TICKS: u32 = 12;
const TICK_GAP: Duration = Duration::from_secs(4);
const TASK: &str = "summarize the page";
const STEER_TEXT: &str = "also mention the footer";
const STEERING_MARKER: &str = "while you were working";

struct Clicks;

impl ActionExecutor for Clicks {
    fn execute(&mut self, _action: &Value) -> ActionOutcome {
        ActionOutcome::Continue {
            observation: "clicked".into(),
        }
    }
}

#[derive(Clone, Default)]
struct DoneEveryTurn {
    turn: Arc<AtomicUsize>,
    seen: Arc<Mutex<Vec<Vec<Value>>>>,
}

impl LlmPort for DoneEveryTurn {
    fn start(&self, messages: Vec<Value>, sink: ReplySlot) {
        let turn = self.turn.fetch_add(1, Ordering::SeqCst);
        self.seen.lock().unwrap().push(messages);
        let message = json!({"tool_calls": [{"id": format!("call_{turn}"), "function": {
            "name": "done", "arguments": "{\"summary\": \"Summarized.\"}"
        }}]});
        let reply = ChatReply {
            tool_calls: parse_message_tool_calls(&message),
            used_native_tools: true,
            ..Default::default()
        };
        fill_slot(&sink, Ok(reply));
    }
}

fn steered_text(messages: &[Value]) -> bool {
    messages.iter().any(|message| {
        message["role"] == "user"
            && message["content"]
                .as_str()
                .is_some_and(|text| text.contains(STEERING_MARKER) && text.contains(STEER_TEXT))
    })
}

#[test]
fn message_during_a_run_steers_instead_of_restarting() {
    let llm = DoneEveryTurn::default();
    let (_sender, receiver) = channel();
    let approvals = Approvals {
        auto_allow: true,
        ..Approvals::default()
    };
    let mut rt = AgentRuntime::new(Clicks, llm.clone(), NullUi, receiver).with_approvals(approvals);
    let mut now = Instant::now();
    rt.start("SYS", TASK, now);
    rt.chat("", STEER_TEXT, now);
    assert_eq!(rt.state.task, TASK);
    assert!(rt.state.running);
    for _ in 0..TICKS {
        now += TICK_GAP;
        rt.tick(now);
    }
    assert!(!rt.state.running);
    assert_eq!(rt.state.task, TASK);
    let seen = llm.seen.lock().unwrap();
    assert!(seen.iter().any(|messages| steered_text(messages)));
    assert!(rt.state.final_answer.is_some());
}

#[test]
fn steering_is_ignored_when_no_run_is_active() {
    let (_sender, receiver) = channel();
    let mut rt = AgentRuntime::new(Clicks, DoneEveryTurn::default(), NullUi, receiver);
    assert!(!rt.steer(STEER_TEXT));
    assert!(rt.state.steering.is_empty());
}
