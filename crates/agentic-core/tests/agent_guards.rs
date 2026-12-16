#[path = "support/null_ui.rs"]
mod null_ui;

use std::sync::mpsc::{Sender, channel};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use agentic_core::agent::{
    ANTI_LOOP_WARNING, ActionExecutor, ActionOutcome, AgentRuntime, CompletionEvent, Failure,
    LlmPort, Observation, ReplySlot, fill_slot,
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

#[test]
fn repeated_identical_action_warns_then_pauses_c14() {
    let (mut rt, probe, _sender) = runtime(false);
    let start = Instant::now();
    rt.start("SYS", "task", start);
    drive(&mut rt, start, 12);
    assert_eq!(probe.executed_actions(), ["click", "click"]);
    let texts = contents(&rt);
    assert!(texts.iter().any(|t| t == ANTI_LOOP_WARNING));
    assert!(
        texts
            .iter()
            .any(|t| t.starts_with("RECOVERY HINT after a failed stagnation:click(e5)"))
    );
    assert_eq!(rt.state.failed_actions, ["click(e5)"]);
    assert!(rt.state.paused && !rt.state.running);
    assert_eq!(rt.state.status_text, "Paused (anti-loop)");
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
fn exhausted_retry_budget_pauses_with_human_summary() {
    let (mut rt, _probe, sender) = runtime(true);
    let mut now = Instant::now();
    rt.start("SYS", "task", now);
    for _ in 0..3 {
        rt.tick(now);
        rt.tick(now);
        rt.state.stagnation = Default::default();
        sender.send(failed_click(now)).unwrap();
        rt.tick(now);
        now += Duration::from_secs(4);
        rt.tick(now);
    }
    let texts = contents(&rt);
    let paused = texts
        .iter()
        .find(|t| t.starts_with("The run paused: "))
        .unwrap();
    assert!(paused.contains("Retry budget exhausted after 2 retries this run."));
    assert_eq!(rt.state.status_text, "Paused (retry budget)");
    assert!(!rt.state.running);
}
