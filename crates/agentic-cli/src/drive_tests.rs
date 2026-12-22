use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

use agentic_core::agent::{LlmPort, ReplySlot, fill_slot};
use agentic_core::llm::{ChatReply, ToolCall};
use agentic_core::settings::{AgentSettings, AppPaths};
use serde_json::{Value, json};

use crate::drive::{final_answer, run_task};

const SCRIPTED_MODEL: &str = "scripted";
const TASK: &str = "say hello";

#[derive(Clone, Default)]
struct ScriptedLlm(Arc<Mutex<VecDeque<ChatReply>>>);

impl ScriptedLlm {
    fn with(replies: Vec<ChatReply>) -> Self {
        Self(Arc::new(Mutex::new(replies.into())))
    }
}

impl LlmPort for ScriptedLlm {
    fn start(&self, _messages: Vec<Value>, sink: ReplySlot) {
        if let Some(reply) = self.0.lock().unwrap_or_else(|e| e.into_inner()).pop_front() {
            fill_slot(&sink, Ok(reply));
        }
    }
}

fn tool_reply(name: &str, arguments: Value) -> ChatReply {
    ChatReply {
        tool_calls: vec![ToolCall {
            id: "call_0".into(),
            name: name.to_string(),
            arguments,
        }],
        model: SCRIPTED_MODEL.into(),
        used_native_tools: true,
        ..Default::default()
    }
}

fn run(replies: Vec<ChatReply>) -> Result<String, String> {
    let home = tempfile::tempdir().unwrap();
    let paths = AppPaths::at(home.path());
    run_task(
        ScriptedLlm::with(replies),
        &paths,
        &AgentSettings::default(),
        false,
        TASK,
    )
}

#[test]
fn done_tool_returns_summary() {
    let answer = run(vec![tool_reply("done", json!({"summary": "hello there"}))]);
    assert_eq!(answer, Ok("hello there".to_string()));
}

#[test]
fn ask_user_becomes_error() {
    let answer = run(vec![tool_reply(
        "ask_user",
        json!({"question": "which file?"}),
    )]);
    let message = answer.unwrap_err();
    assert!(message.contains("which file?"));
}

#[test]
fn final_answer_prefers_done_observation() {
    let messages = vec![
        json!({"role": "assistant", "content": "thinking"}),
        json!({"role": "tool", "content": "ok: done all finished"}),
    ];
    assert_eq!(final_answer(&messages), Some("all finished".to_string()));
}

#[test]
fn final_answer_falls_back_to_last_assistant_text() {
    let messages = vec![
        json!({"role": "assistant", "content": "first"}),
        json!({"role": "assistant", "content": "  "}),
        json!({"role": "assistant", "content": "last"}),
    ];
    assert_eq!(final_answer(&messages), Some("last".to_string()));
}

#[test]
fn final_answer_is_none_without_messages() {
    assert_eq!(final_answer(&[]), None);
}
