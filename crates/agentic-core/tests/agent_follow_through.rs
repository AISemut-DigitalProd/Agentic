#[path = "support/null_ui.rs"]
mod null_ui;

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::channel;
use std::time::{Duration, Instant};

use agentic_core::agent::{
    ActionExecutor, ActionOutcome, AgentRuntime, AgentState, LlmPort, ReplySlot, fill_slot,
};
use agentic_core::approval::Approvals;
use agentic_core::guard::PROMISE_NAG;
use agentic_core::llm::ChatReply;
use agentic_core::ui_text::{Locale, set_active_locale};
use null_ui::NullUi;
use serde_json::Value;

const TICKS: u32 = 20;
const TICK_GAP: Duration = Duration::from_secs(4);
const PROMISE_REPLY: &str = "Halamannya sudah terbuka. Sekarang saya akan mengecek harganya.";
const RESULT_REPLY: &str = "Harga saat ini Rp15.000 per kilo.";

struct NoActions;

impl ActionExecutor for NoActions {
    fn execute(&mut self, _action: &Value) -> ActionOutcome {
        ActionOutcome::Continue {
            observation: "ok".into(),
        }
    }
}

struct ScriptedReplies {
    replies: Vec<&'static str>,
    turn: AtomicUsize,
}

impl LlmPort for ScriptedReplies {
    fn start(&self, _messages: Vec<Value>, sink: ReplySlot) {
        let turn = self.turn.fetch_add(1, Ordering::SeqCst);
        let last = self.replies.len() - 1;
        let content = self.replies[turn.min(last)];
        let reply = ChatReply {
            content: content.into(),
            ..Default::default()
        };
        fill_slot(&sink, Ok(reply));
    }
}

fn run(replies: Vec<&'static str>) -> AgentState {
    set_active_locale(Locale::English);
    let (_sender, receiver) = channel();
    let approvals = Approvals {
        auto_allow: true,
        ..Approvals::default()
    };
    let llm = ScriptedReplies {
        replies,
        turn: AtomicUsize::new(0),
    };
    let mut rt = AgentRuntime::new(NoActions, llm, NullUi, receiver).with_approvals(approvals);
    let mut now = Instant::now();
    rt.start("SYS", "cek harga cabai di tab ini", now);
    for _ in 0..TICKS {
        now += TICK_GAP;
        rt.tick(now);
    }
    rt.state
}

fn nag_count(state: &AgentState) -> usize {
    state
        .messages
        .iter()
        .filter_map(|message| message["content"].as_str())
        .filter(|text| text.contains(PROMISE_NAG))
        .count()
}

#[test]
fn promise_ending_is_sent_back_to_work() {
    let state = run(vec![PROMISE_REPLY, RESULT_REPLY]);
    assert!(!state.running);
    assert_eq!(nag_count(&state), 1);
    let answer = state.final_answer.expect("final answer");
    assert!(answer.contains(RESULT_REPLY));
}

#[test]
fn repeated_promise_is_nagged_only_once() {
    let state = run(vec![PROMISE_REPLY]);
    assert!(!state.running);
    assert_eq!(nag_count(&state), 1);
    assert!(state.final_answer.is_some());
}

#[test]
fn direct_answer_is_not_nagged() {
    let state = run(vec![RESULT_REPLY]);
    assert!(!state.running);
    assert_eq!(nag_count(&state), 0);
}
