#![allow(dead_code)]

use std::sync::mpsc::channel;
use std::time::Instant;

use agentic_core::agent::AgentRuntime;
use agentic_core::llm::ChatReply;

use super::recording_ui::RecordingUi;
use super::stub_ports::{PageStub, QueueLlm, Runtime};

pub const DEFAULT_TASK: &str = "task";

pub fn run_configured(
    replies: Vec<ChatReply>,
    ticks: usize,
    configure: impl FnOnce(Runtime) -> Runtime,
) -> (Runtime, RecordingUi, QueueLlm) {
    run_task(DEFAULT_TASK, replies, ticks, configure)
}

pub fn run_task(
    task: &str,
    replies: Vec<ChatReply>,
    ticks: usize,
    configure: impl FnOnce(Runtime) -> Runtime,
) -> (Runtime, RecordingUi, QueueLlm) {
    let (ui, llm) = (RecordingUi::default(), QueueLlm::default());
    llm.0.lock().unwrap().extend(replies);
    let (_sender, receiver) = channel();
    let mut rt = configure(AgentRuntime::new(
        PageStub,
        llm.clone(),
        ui.clone(),
        receiver,
    ));
    let now = Instant::now();
    rt.start("SYS", task, now);
    for _ in 0..ticks {
        rt.tick(now);
    }
    (rt, ui, llm)
}
