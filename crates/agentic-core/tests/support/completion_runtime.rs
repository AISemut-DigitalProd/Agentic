#![allow(dead_code)]

use std::sync::mpsc::{Sender, channel};
use std::sync::{Arc, Mutex};
use std::time::Instant;

use agentic_core::agent::{AgentRuntime, CompletionEvent};
use serde_json::json;

use crate::fakes::{FakeLlm, Probe, RecordingExecutor, Script};
use crate::null_ui::NullUi;
use crate::replies::reply_with_call;

pub type TestRuntime = AgentRuntime<RecordingExecutor, FakeLlm, NullUi>;

pub fn started(action: &str) -> (TestRuntime, Arc<Probe>, Sender<CompletionEvent>, Instant) {
    let reply = reply_with_call(action, json!({"ref": "e1"}));
    started_with(action, Script::Queue(Mutex::new([reply].into())))
}

pub fn started_with(
    action: &str,
    script: Script,
) -> (TestRuntime, Arc<Probe>, Sender<CompletionEvent>, Instant) {
    let probe = Arc::new(Probe::default());
    let (sender, receiver) = channel();
    let executor = RecordingExecutor {
        probe: Arc::clone(&probe),
        async_actions: vec![action.to_string()],
    };
    let llm = FakeLlm {
        script,
        probe: Arc::clone(&probe),
    };
    let mut runtime = AgentRuntime::new(executor, llm, NullUi, receiver);
    runtime.approvals_mut().auto_allow = true;
    let now = Instant::now();
    runtime.start("SYSTEM", "task", now);
    runtime.tick(now);
    runtime.tick(now);
    assert!(runtime.state.awaiting_completion);
    (runtime, probe, sender, now)
}
