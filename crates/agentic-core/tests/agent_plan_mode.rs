#[path = "support/fakes.rs"]
mod fakes;
#[path = "support/null_ui.rs"]
mod null_ui;
#[path = "support/replies.rs"]
mod replies;

use std::collections::VecDeque;
use std::sync::mpsc::channel;
use std::sync::{Arc, Mutex};
use std::time::Instant;

use agentic_core::agent::{AgentRuntime, TICK_INTERVAL, plan_mode_tools};
use agentic_core::approval::Approvals;
use agentic_core::tools::{agent_tools, is_read_only, tool_name};
use fakes::{FakeLlm, Probe, RecordingExecutor, Script};
use null_ui::NullUi;
use replies::reply_with_call;
use serde_json::json;

const PLAN_TEXT: &str = "1. create x.txt";

fn run_plan_session(
    plan_mode: bool,
) -> (Arc<Probe>, AgentRuntime<RecordingExecutor, FakeLlm, NullUi>) {
    let probe = Arc::new(Probe::default());
    let (_sender, receiver) = channel();
    let executor = RecordingExecutor {
        probe: Arc::clone(&probe),
        async_actions: Vec::new(),
    };
    let script = Script::Queue(Mutex::new(VecDeque::from(vec![
        reply_with_call("click", json!({"selector": "#save"})),
        reply_with_call("list_tabs", json!({})),
        reply_with_call("done", json!({"summary": PLAN_TEXT})),
        reply_with_call("done", json!({"summary": PLAN_TEXT})),
    ])));
    let llm = FakeLlm {
        script,
        probe: Arc::clone(&probe),
    };
    let approvals = Approvals {
        auto_allow: true,
        ..Approvals::default()
    };
    let mut runtime = AgentRuntime::new(executor, llm, NullUi, receiver).with_approvals(approvals);
    runtime.set_plan_mode(plan_mode);
    let mut now = Instant::now();
    runtime.start("SYSTEM", "buat file x.txt", now);
    for _ in 0..20 {
        now += TICK_INTERVAL;
        runtime.tick(now);
    }
    (probe, runtime)
}

#[test]
fn plan_mode_refuses_writes_and_keeps_reads() {
    let (probe, runtime) = run_plan_session(true);
    assert_eq!(probe.executed_actions(), ["list_tabs"]);
    assert_eq!(runtime.state.final_answer.as_deref(), Some(PLAN_TEXT));
    let refusal = runtime.state.messages.iter().any(|message| {
        message["content"]
            .as_str()
            .is_some_and(|text| text.contains("Plan mode is read-only"))
    });
    assert!(refusal);
}

#[test]
fn plan_mode_adds_the_system_sentence() {
    let (_probe, runtime) = run_plan_session(true);
    let system = runtime.state.messages[0]["content"].as_str().unwrap();
    assert!(system.contains("PLAN MODE is active"));
}

#[test]
fn default_runs_still_write() {
    let (probe, runtime) = run_plan_session(false);
    assert_eq!(probe.executed_actions(), ["click", "list_tabs"]);
    assert!(
        !runtime.state.messages[0]["content"]
            .as_str()
            .unwrap()
            .contains("PLAN MODE")
    );
}

#[test]
fn plan_mode_tells_the_llm_port() {
    let (probe, _runtime) = run_plan_session(true);
    assert!(probe.llm_plan_mode());
    let (probe, _runtime) = run_plan_session(false);
    assert!(!probe.llm_plan_mode());
}

#[test]
fn plan_mode_tool_list_drops_write_tools() {
    let all = agent_tools();
    let kept = plan_mode_tools(&all);
    let names: Vec<&str> = kept.iter().map(tool_name).collect();
    assert!(names.contains(&"done"));
    assert!(names.contains(&"list_tabs"));
    assert!(!names.contains(&"click"));
    assert!(kept.len() < all.len());
    assert!(names.iter().all(|name| {
        is_read_only(name)
            || [
                "done",
                "ask_user",
                "need_continuation",
                "memory",
                "tool_search",
                "schedule",
            ]
            .contains(name)
    }));
}
