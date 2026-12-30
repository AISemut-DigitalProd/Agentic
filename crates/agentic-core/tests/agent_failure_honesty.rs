#[path = "support/null_ui.rs"]
mod null_ui;

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::channel;
use std::time::{Duration, Instant};

use agentic_core::agent::{
    ActionExecutor, ActionOutcome, AgentRuntime, AgentState, LlmPort, ReplySlot, fill_slot,
};
use agentic_core::approval::Approvals;
use agentic_core::guard::{FAILURE_NAG, failure_gate, unrecovered_failures};
use agentic_core::llm::{ChatReply, parse_message_tool_calls};
use agentic_core::ui_text::{Locale, set_active_locale};
use null_ui::NullUi;
use serde_json::{Value, json};

const TICKS: u32 = 20;
const TICK_GAP: Duration = Duration::from_secs(4);
const CLICK_FAILURE: &str = "Error: element not found";
const FAILED_NOTE: &str = "failed and were not recovered: click";
const DONE_ARGUMENTS: &str = "{\"summary\": \"Clicked the button.\"}";
const CLICK_ARGUMENTS: &str = "{\"ref\": \"e1\"}";

struct ScriptedClicks {
    results: Vec<&'static str>,
}

impl ActionExecutor for ScriptedClicks {
    fn execute(&mut self, _action: &Value) -> ActionOutcome {
        let observation = if self.results.is_empty() {
            "clicked"
        } else {
            self.results.remove(0)
        };
        ActionOutcome::Continue {
            observation: observation.into(),
        }
    }
}

struct ClicksThenDone {
    clicks: usize,
    turn: AtomicUsize,
}

impl LlmPort for ClicksThenDone {
    fn start(&self, _messages: Vec<Value>, sink: ReplySlot) {
        let turn = self.turn.fetch_add(1, Ordering::SeqCst);
        let (name, raw) = if turn < self.clicks {
            ("click", CLICK_ARGUMENTS)
        } else {
            ("done", DONE_ARGUMENTS)
        };
        let id = format!("call_{turn}");
        let message =
            json!({"tool_calls": [{"id": id, "function": {"name": name, "arguments": raw}}]});
        let reply = ChatReply {
            tool_calls: parse_message_tool_calls(&message),
            used_native_tools: true,
            ..Default::default()
        };
        fill_slot(&sink, Ok(reply));
    }
}

fn run(clicks: usize, results: Vec<&'static str>) -> AgentState {
    set_active_locale(Locale::English);
    let (_sender, receiver) = channel();
    let approvals = Approvals {
        auto_allow: true,
        ..Approvals::default()
    };
    let llm = ClicksThenDone {
        clicks,
        turn: AtomicUsize::new(0),
    };
    let executor = ScriptedClicks { results };
    let mut rt = AgentRuntime::new(executor, llm, NullUi, receiver).with_approvals(approvals);
    let mut now = Instant::now();
    rt.start("SYS", "click the button", now);
    for _ in 0..TICKS {
        now += TICK_GAP;
        rt.tick(now);
    }
    rt.state
}

fn told_failure(state: &AgentState) -> bool {
    let marker = FAILURE_NAG.split('[').next().unwrap_or_default();
    state
        .messages
        .iter()
        .filter_map(|message| message["content"].as_str())
        .any(|text| text.starts_with(marker))
}

#[test]
fn failed_action_is_flagged_in_the_final_answer() {
    let state = run(1, vec![CLICK_FAILURE]);
    assert!(!state.running);
    assert!(told_failure(&state));
    let answer = state.final_answer.expect("final answer");
    assert!(answer.contains(FAILED_NOTE));
}

#[test]
fn recovered_action_is_not_flagged() {
    let state = run(2, vec![CLICK_FAILURE, "clicked"]);
    assert!(!state.running);
    assert!(unrecovered_failures(&state).is_empty());
    let answer = state.final_answer.expect("final answer");
    assert!(!answer.contains(FAILED_NOTE));
}

#[test]
fn failure_gate_nags_once() {
    let mut state = AgentState::default();
    state
        .failed_tool_traces
        .push(("click".into(), CLICK_FAILURE.into()));
    let nag = failure_gate(&mut state).expect("failure nag");
    assert!(nag.message.contains("[click]"));
    assert!(failure_gate(&mut state).is_none());
}
