#[path = "support/null_ui.rs"]
mod null_ui;

use std::sync::mpsc::{Sender, channel};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use agentic_core::agent::{
    ActionExecutor, ActionOutcome, AgentRuntime, CompletionEvent, Failure, LlmPort, Observation,
    ReplySlot, RunOrigin, TOOL_LOOP_HALT_STATUS, fill_slot,
};
use agentic_core::approval::Approvals;
use agentic_core::llm::{ChatReply, ToolCall};
use null_ui::NullUi;
use serde_json::{Value, json};

#[derive(Default)]
struct Probe(Mutex<Vec<String>>);

impl Probe {
    fn executed_actions(&self) -> Vec<String> {
        self.0.lock().unwrap().clone()
    }
}

struct ClickExecutor {
    probe: Arc<Probe>,
    run_async: bool,
}

impl ActionExecutor for ClickExecutor {
    fn execute(&mut self, action: &Value) -> ActionOutcome {
        let name = action["action"].as_str().unwrap_or_default().to_string();
        self.probe.0.lock().unwrap().push(name.clone());
        if self.run_async {
            return ActionOutcome::Async;
        }
        ActionOutcome::Continue {
            observation: format!("{name} ok"),
        }
    }
}

struct RepeatClick;

impl LlmPort for RepeatClick {
    fn start(&self, _messages: Vec<Value>, sink: ReplySlot) {
        let call = ToolCall {
            id: "call_0".into(),
            name: "click".into(),
            arguments: json!({"ref": "e5"}),
        };
        let reply = ChatReply {
            tool_calls: vec![call],
            used_native_tools: true,
            ..Default::default()
        };
        fill_slot(&sink, Ok(reply));
    }
}

type TestRuntime = AgentRuntime<ClickExecutor, RepeatClick, NullUi>;

fn runtime(run_async: bool) -> (TestRuntime, Arc<Probe>, Sender<CompletionEvent>) {
    let probe = Arc::new(Probe::default());
    let executor = ClickExecutor {
        probe: Arc::clone(&probe),
        run_async,
    };
    let (sender, receiver) = channel();
    let approvals = Approvals {
        auto_allow: true,
        ..Approvals::default()
    };
    let rt = AgentRuntime::new(executor, RepeatClick, NullUi, receiver).with_approvals(approvals);
    (rt, probe, sender)
}

fn contents(rt: &TestRuntime) -> Vec<String> {
    rt.state
        .messages
        .iter()
        .filter_map(|m| m["content"].as_str().map(str::to_string))
        .collect()
}

fn drive(rt: &mut TestRuntime, from: Instant, ticks: u32) -> Instant {
    let mut now = from;
    for _ in 0..ticks {
        now += Duration::from_secs(4);
        rt.tick(now);
    }
    now
}

const NO_PROGRESS_WARNING: &str = "[Tool loop warning: no_progress_warning; count=2;";
const TOOL_LOOP_ADVICE_KEY: &str = "tool_loop_advice";
const NO_PROGRESS_BLOCK_LIMIT: usize = 5;

#[test]
fn repeated_identical_action_only_warns_in_interactive_runs_c14() {
    let (mut rt, probe, _sender) = runtime(false);
    let start = Instant::now();
    rt.start("SYS", "task", start);
    drive(&mut rt, start, 12);
    assert!(probe.executed_actions().len() > NO_PROGRESS_BLOCK_LIMIT);
    let texts = contents(&rt);
    assert!(texts.iter().any(|t| t.contains(NO_PROGRESS_WARNING)));
    assert!(!texts.iter().any(|t| t.contains(TOOL_LOOP_ADVICE_KEY)));
    assert!(rt.state.failed_actions.is_empty());
    assert_ne!(rt.state.status_text, TOOL_LOOP_HALT_STATUS);
}

#[test]
fn repeated_identical_action_is_blocked_in_scheduled_runs_c14() {
    let (mut rt, probe, _sender) = runtime(false);
    let start = Instant::now();
    rt.start_as(RunOrigin::Scheduled, "SYS", "task", start);
    drive(&mut rt, start, 12);
    assert_eq!(probe.executed_actions().len(), NO_PROGRESS_BLOCK_LIMIT);
    let texts = contents(&rt);
    assert!(texts.iter().any(|t| t.contains(TOOL_LOOP_ADVICE_KEY)));
    assert_eq!(rt.state.failed_actions, ["click(e5)"]);
}

fn failed_click(now: Instant) -> CompletionEvent {
    let failure = Failure {
        key: "browser.click".into(),
        detail: "not found e9".into(),
    };
    let observation = Observation::new("Hasil aksi click: not found e9", now).failed(Some(failure));
    CompletionEvent::Observation(observation)
}

fn tool_after(rt: &TestRuntime, index: usize) -> Value {
    rt.state.messages[index].clone()
}

#[test]
fn failed_page_action_gets_recovery_hint_and_backoff() {
    let (mut rt, _probe, sender) = runtime(true);
    let now = Instant::now();
    rt.start("SYS", "task", now);
    rt.tick(now);
    rt.tick(now);
    assert!(rt.state.awaiting_completion);
    let before = rt.state.messages.len();
    sender.send(failed_click(now)).unwrap();
    rt.tick(now);
    let hint = tool_after(&rt, before);
    assert_eq!(hint["role"], "tool");
    assert!(
        hint["content"]
            .as_str()
            .unwrap()
            .contains("(SelectorNotFound)")
    );
    assert_eq!(tool_after(&rt, before + 1)["role"], "user");
    assert_eq!(rt.state.pending_at, Some(now + Duration::from_millis(400)));
}

#[test]
fn exhausted_retry_budget_stops_the_run_with_a_reason() {
    let (mut rt, _probe, sender) = runtime(true);
    let mut now = Instant::now();
    rt.start("SYS", "task", now);
    for _ in 0..3 {
        rt.tick(now);
        rt.tick(now);
        rt.state.tool_loop.reset();
        sender.send(failed_click(now)).unwrap();
        rt.tick(now);
        now += Duration::from_secs(4);
        rt.tick(now);
    }
    let texts = contents(&rt);
    let stopped = texts
        .iter()
        .find(|t| t.starts_with("The run stopped: "))
        .unwrap();
    assert!(stopped.contains("Retry budget exhausted after 2 retries this run."));
    assert_eq!(rt.state.status_text, "Stopped (retry budget ran out)");
    assert!(!rt.state.running);
    assert!(!rt.state.paused);
}
