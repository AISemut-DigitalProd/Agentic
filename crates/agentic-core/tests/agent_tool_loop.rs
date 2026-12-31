#[path = "support/null_ui.rs"]
mod null_ui;

use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::mpsc::channel;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use agentic_core::agent::{
    ActionExecutor, ActionOutcome, AgentRuntime, LlmPort, ReplySlot, RunOrigin,
    TOOL_LOOP_HALT_STATUS, fill_slot,
};
use agentic_core::approval::Approvals;
use agentic_core::guard::SAME_TOOL_FAILURE_HALT_AFTER;
use agentic_core::llm::{ChatReply, ToolCall};
use null_ui::NullUi;
use serde_json::{Value, json};

const TICKS: u32 = 30;
const TICK_GAP: Duration = Duration::from_secs(4);
const FAILED_CLICK: &str = "Error: element not found";
const HALT_CODE: &str = "same_tool_failure_halt";
const REPEAT_REFUSAL: &str = "already ran this exact click call";
const EXECUTED_BEFORE_REFUSAL: u32 = 2;

#[derive(Default)]
struct FailingClicks(Mutex<u32>);

impl FailingClicks {
    fn count(&self) -> u32 {
        *self.0.lock().unwrap()
    }
}

struct FailingExecutor(Arc<FailingClicks>);

impl ActionExecutor for FailingExecutor {
    fn execute(&mut self, _action: &Value) -> ActionOutcome {
        *self.0.0.lock().unwrap() += 1;
        ActionOutcome::Continue {
            observation: FAILED_CLICK.into(),
        }
    }
}

struct ClickingModel {
    vary_target: bool,
    calls: AtomicU32,
}

impl LlmPort for ClickingModel {
    fn start(&self, _messages: Vec<Value>, sink: ReplySlot) {
        let index = self.calls.fetch_add(1, Ordering::SeqCst);
        let target = if self.vary_target { index } else { 0 };
        let call = ToolCall {
            id: format!("call_{index}"),
            name: "click".into(),
            arguments: json!({"ref": format!("e{target}")}),
        };
        let reply = ChatReply {
            tool_calls: vec![call],
            used_native_tools: true,
            ..Default::default()
        };
        fill_slot(&sink, Ok(reply));
    }
}

type TestRuntime = AgentRuntime<FailingExecutor, ClickingModel, NullUi>;

fn run(origin: RunOrigin, vary_target: bool) -> (TestRuntime, Arc<FailingClicks>) {
    let clicks = Arc::new(FailingClicks::default());
    let model = ClickingModel {
        vary_target,
        calls: AtomicU32::new(0),
    };
    let (_sender, receiver) = channel();
    let approvals = Approvals {
        auto_allow: true,
        ..Approvals::default()
    };
    let executor = FailingExecutor(Arc::clone(&clicks));
    let mut rt = AgentRuntime::new(executor, model, NullUi, receiver).with_approvals(approvals);
    let mut now = Instant::now();
    rt.start_as(origin, "SYS", "task", now);
    for _ in 0..TICKS {
        now += TICK_GAP;
        rt.tick(now);
    }
    (rt, clicks)
}

fn any_message_contains(rt: &TestRuntime, needle: &str) -> bool {
    rt.state
        .messages
        .iter()
        .filter_map(|m| m["content"].as_str())
        .any(|text| text.contains(needle))
}

#[test]
fn identical_failing_call_is_refused_on_the_third_attempt_in_every_origin() {
    for origin in [
        RunOrigin::Interactive,
        RunOrigin::Scheduled,
        RunOrigin::Gateway,
    ] {
        let (rt, clicks) = run(origin, false);
        assert_eq!(clicks.count(), EXECUTED_BEFORE_REFUSAL);
        assert!(any_message_contains(&rt, REPEAT_REFUSAL));
    }
}

#[test]
fn interactive_run_never_halts_on_repeated_tool_failures() {
    let (rt, clicks) = run(RunOrigin::Interactive, true);
    assert!(clicks.count() > SAME_TOOL_FAILURE_HALT_AFTER);
    assert!(!any_message_contains(&rt, HALT_CODE));
    assert_ne!(rt.state.status_text, TOOL_LOOP_HALT_STATUS);
}

#[test]
fn scheduled_run_pauses_after_eighth_failure_of_the_same_tool() {
    let (rt, clicks) = run(RunOrigin::Scheduled, true);
    assert_eq!(clicks.count(), SAME_TOOL_FAILURE_HALT_AFTER);
    assert!(any_message_contains(&rt, HALT_CODE));
    assert_eq!(rt.state.status_text, TOOL_LOOP_HALT_STATUS);
    assert!(rt.state.paused && !rt.state.running);
}

#[test]
fn resume_keeps_origin_and_clears_tool_loop_counters() {
    let (mut rt, clicks) = run(RunOrigin::Scheduled, true);
    rt.resume(Instant::now());
    assert_eq!(rt.state.origin, RunOrigin::Scheduled);
    let before = clicks.count();
    let mut now = Instant::now();
    for _ in 0..TICKS {
        now += TICK_GAP;
        rt.tick(now);
    }
    assert_eq!(clicks.count(), before + SAME_TOOL_FAILURE_HALT_AFTER);
}
