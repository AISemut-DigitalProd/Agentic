#[path = "support/fake_workers.rs"]
mod fake_workers;
#[path = "support/recording_ui.rs"]
mod recording_ui;
#[path = "support/replies.rs"]
mod replies;
#[path = "support/stub_ports.rs"]
mod stub_ports;

use std::sync::Arc;
use std::sync::mpsc::{Sender, channel};
use std::thread::sleep;
use std::time::{Duration, Instant};

use agentic_core::agent::{AgentRuntime, CompletionEvent, DELEGATE_UNAVAILABLE, SUBAGENT_DONE_LOG};
use agentic_core::approval::Approvals;
use agentic_core::delegate::{DelegateRunner, GOAL_REQUIRED, MAX_ACTIVE_WORKERS};
use agentic_core::llm::{ChatReply, ModelSpec, ToolCall};
use agentic_core::settings::AgentSettings;
use fake_workers::FakeWorkers;
use recording_ui::RecordingUi;
use replies::{reply_with_call, text_reply};
use serde_json::json;
use stub_ports::{PageStub, QueueLlm, Runtime, tool_contents};

const STEP: Duration = Duration::from_secs(1);
const POLL: Duration = Duration::from_millis(10);
const POLL_LIMIT: u32 = 300;

fn delegate_reply(goals: &[&str]) -> ChatReply {
    ChatReply {
        tool_calls: goals
            .iter()
            .enumerate()
            .map(|(index, goal)| ToolCall {
                id: format!("call_{index}"),
                name: "delegate_task".into(),
                arguments: json!({"goal": goal, "role": "researcher"}),
            })
            .collect(),
        model: "Qwen".into(),
        used_native_tools: true,
        ..Default::default()
    }
}

fn runtime(
    tokio: &tokio::runtime::Runtime,
    workers: &FakeWorkers,
) -> (Runtime, QueueLlm, RecordingUi) {
    let (ui, llm) = (RecordingUi::default(), QueueLlm::default());
    let (sender, receiver): (Sender<CompletionEvent>, _) = channel();
    let settings = AgentSettings {
        models: vec![ModelSpec {
            label: "w".into(),
            ..ModelSpec::default()
        }],
        ..AgentSettings::default()
    };
    let runner = DelegateRunner::new(
        Arc::new(workers.clone()),
        settings,
        tokio.handle().clone(),
        sender,
    );
    let rt = AgentRuntime::new(PageStub, llm.clone(), ui.clone(), receiver)
        .with_approvals(Approvals {
            auto_allow: true,
            ..Approvals::default()
        })
        .with_delegate(runner);
    (rt, llm, ui)
}

fn wait_until(mut ready: impl FnMut() -> bool) {
    for _ in 0..POLL_LIMIT {
        if ready() {
            return;
        }
        sleep(POLL);
    }
    panic!("condition not reached");
}

#[test]
fn a_third_worker_waits_until_one_of_two_active_workers_finishes() {
    let tokio = tokio::runtime::Runtime::new().unwrap();
    let workers = FakeWorkers::default();
    let (mut rt, llm, ui) = runtime(&tokio, &workers);
    llm.0.lock().unwrap().extend([
        delegate_reply(&["a", "b", "c"]),
        reply_with_call("done", json!({"summary": "ok"})),
    ]);
    let start = Instant::now();
    rt.start("SYS", "riset paralel", start);
    rt.tick(start);
    rt.tick(start + STEP);
    assert_eq!(rt.state.delegates_pending, 3);
    wait_until(|| workers.started_count() == MAX_ACTIVE_WORKERS);
    sleep(POLL * 5);
    assert_eq!(
        workers.started_count(),
        MAX_ACTIVE_WORKERS,
        "third worker must wait"
    );
    workers.release.add_permits(1);
    wait_until(|| workers.started_count() == 3);
    workers.release.add_permits(2);
    let mut at = start + STEP * 2;
    wait_until(|| {
        rt.tick(at);
        at += STEP;
        !rt.state.running
    });
    let contents = tool_contents(&rt);
    assert_eq!(contents.len(), 4);
    assert!(
        contents[..3]
            .iter()
            .all(|c| c == "[Worker: w | Role: researcher]\nworker answer")
    );
    assert_eq!(contents[3], "ok: done ok");
    let logs = ui.lines();
    assert_eq!(logs.iter().filter(|l| *l == SUBAGENT_DONE_LOG).count(), 3);
    assert!(logs.contains(&"🤝 Worker [w] (researcher): a".to_string()));
}

#[test]
fn delegate_needs_a_goal_and_a_configured_runner() {
    let tokio = tokio::runtime::Runtime::new().unwrap();
    let workers = FakeWorkers::default();
    let (mut rt, llm, _) = runtime(&tokio, &workers);
    llm.0.lock().unwrap().extend([
        reply_with_call("delegate_task", json!({"goal": "  "})),
        text_reply("ok"),
    ]);
    let start = Instant::now();
    rt.start("SYS", "x", start);
    for tick in 0..6 {
        rt.tick(start + STEP * tick);
    }
    assert_eq!(tool_contents(&rt)[0], GOAL_REQUIRED);
    let (ui, llm) = (RecordingUi::default(), QueueLlm::default());
    llm.0.lock().unwrap().extend([
        reply_with_call("delegate_task", json!({"goal": "g"})),
        text_reply("ok"),
    ]);
    let (_sender, receiver) = channel();
    let mut bare = AgentRuntime::new(PageStub, llm, ui, receiver).with_approvals(Approvals {
        auto_allow: true,
        ..Approvals::default()
    });
    bare.start("SYS", "x", start);
    for tick in 0..6 {
        bare.tick(start + STEP * tick);
    }
    assert_eq!(tool_contents(&bare)[0], DELEGATE_UNAVAILABLE);
}

#[test]
fn results_from_a_stopped_run_are_ignored() {
    let tokio = tokio::runtime::Runtime::new().unwrap();
    let workers = FakeWorkers::default();
    let (mut rt, llm, ui) = runtime(&tokio, &workers);
    llm.0.lock().unwrap().push_back(delegate_reply(&["a"]));
    let start = Instant::now();
    rt.start("SYS", "x", start);
    rt.tick(start);
    rt.tick(start + STEP);
    wait_until(|| workers.started_count() == 1);
    rt.stop();
    workers.release.add_permits(1);
    sleep(POLL * 10);
    rt.tick(start + STEP);
    assert!(rt.state.messages.is_empty());
    assert!(!ui.lines().contains(&SUBAGENT_DONE_LOG.to_string()));
}
