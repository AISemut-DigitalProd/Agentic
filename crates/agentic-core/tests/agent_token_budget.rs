#[path = "support/fakes.rs"]
mod fakes;
#[path = "support/null_ui.rs"]
mod null_ui;
#[path = "support/replies.rs"]
mod replies;

use std::sync::Arc;
use std::sync::mpsc::channel;
use std::time::Instant;

use agentic_core::agent::{AgentRuntime, TICK_INTERVAL};
use agentic_core::settings::AgentSettings;
use agentic_core::ui_text::TOKEN_BUDGET_STATUS;
use fakes::{FakeLlm, Probe, RecordingExecutor, Script};
use null_ui::NullUi;
use replies::reply_with_calls;

const SMALL_BUDGET: u64 = 30;
const TICKS: usize = 40;

type TestRuntime = AgentRuntime<RecordingExecutor, FakeLlm, NullUi>;

fn budgeted_runtime(budget: u64) -> (TestRuntime, Arc<Probe>) {
    let probe = Arc::new(Probe::default());
    let (_sender, receiver) = channel();
    let executor = RecordingExecutor {
        probe: Arc::clone(&probe),
        async_actions: Default::default(),
    };
    let llm = FakeLlm {
        script: Script::Repeat(reply_with_calls(&["scroll"])),
        probe: Arc::clone(&probe),
    };
    let mut runtime = AgentRuntime::new(executor, llm, NullUi, receiver);
    runtime.apply_settings(&AgentSettings {
        agent_max_run_tokens: budget,
        agent_max_steps: 0,
        agent_auto_continue: false,
        ..AgentSettings::default()
    });
    (runtime, probe)
}

fn run_ticks(runtime: &mut TestRuntime, now: &mut Instant) {
    for _ in 0..TICKS {
        *now += TICK_INTERVAL;
        runtime.tick(*now);
    }
}

#[test]
fn run_pauses_once_its_token_budget_is_spent() {
    let (mut rt, probe) = budgeted_runtime(SMALL_BUDGET);
    let mut now = Instant::now();
    rt.start("SYSTEM", "loop", now);
    run_ticks(&mut rt, &mut now);
    assert!(rt.state.paused);
    assert!(!rt.state.running);
    assert_eq!(rt.state.status_text, TOKEN_BUDGET_STATUS);
    assert_eq!(probe.llm_start_count(), 3);
}

#[test]
fn resume_grants_a_fresh_budget() {
    let (mut rt, probe) = budgeted_runtime(SMALL_BUDGET);
    let mut now = Instant::now();
    rt.start("SYSTEM", "loop", now);
    run_ticks(&mut rt, &mut now);
    rt.resume(now);
    run_ticks(&mut rt, &mut now);
    assert!(rt.state.paused);
    assert_eq!(probe.llm_start_count(), 6);
}

#[test]
fn zero_budget_means_unlimited() {
    let (mut rt, probe) = budgeted_runtime(0);
    let mut now = Instant::now();
    rt.start("SYSTEM", "loop", now);
    run_ticks(&mut rt, &mut now);
    assert!(rt.state.running);
    assert!(probe.llm_start_count() > 3);
}
