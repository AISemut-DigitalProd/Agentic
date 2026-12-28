#![allow(dead_code)]

use agentic_core::llm::ChatReply;
use serde_json::json;

use super::recording_ui::RecordingUi;
use super::replies::reply_with_call;
use super::stub_ports::{QueueLlm, Runtime};
use super::stub_runtime::run_configured;

pub fn run(replies: Vec<ChatReply>, ticks: usize) -> (Runtime, RecordingUi, QueueLlm) {
    run_configured(replies, ticks, |rt| rt)
}

pub fn plan_call() -> ChatReply {
    let arguments = json!({"milestones": ["Buka", "Isi form", "Kirim"], "success": "terkirim"});
    reply_with_call("plan", arguments)
}
