use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

use agentic_core::agent::{LlmPort, ReplySlot, fill_slot};
use agentic_core::llm::{ChatReply, ToolCall};
use agentic_core::settings::{AgentSettings, AppPaths};
use serde_json::{Value, json};

use crate::drive::{final_answer, headless_prompt, run_task, run_task_probed};
use crate::run_options::RunOptions;
use crate::run_probe::RunProbe;

const SCRIPTED_MODEL: &str = "scripted";
const SCRIPT_ENDED: &str = "script ended";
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

#[derive(Clone)]
struct FailingLlm(&'static str);

impl LlmPort for FailingLlm {
    fn start(&self, _messages: Vec<Value>, sink: ReplySlot) {
        fill_slot(&sink, Err(self.0.to_string()));
    }
}

const DAILY_QUOTA_ERROR: &str =
    "All models failed — OpenRouter Free: Rate limit exceeded: free-models-per-day";

#[test]
fn model_outage_is_reported_instead_of_a_missing_answer() {
    let home = tempfile::tempdir().unwrap();
    let paths = AppPaths::at(home.path());
    let outcome = run_task(
        FailingLlm(DAILY_QUOTA_ERROR),
        &paths,
        &AgentSettings::default(),
        false,
        TASK,
    );
    let message = outcome.unwrap_err();
    assert!(
        message.starts_with("the model was unavailable: "),
        "{message}"
    );
    assert!(message.contains("free-models-per-day"));
}

#[test]
fn a_cancelled_probe_stops_the_run() {
    let home = tempfile::tempdir().unwrap();
    let paths = AppPaths::at(home.path());
    let probe = RunProbe::default();
    probe.cancel();
    let outcome = run_task_probed(
        ScriptedLlm::default(),
        &paths,
        &AgentSettings::default(),
        RunOptions::new(false),
        TASK,
        &probe,
    );
    assert_eq!(outcome, Err("run cancelled".to_string()));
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

#[test]
fn bare_summary_json_reply_is_answered_once_without_extra_keys() {
    let reply = ChatReply {
        content: r#"{"summary": "391", "question": "lagi?", "language": "id"}"#.into(),
        model: SCRIPTED_MODEL.into(),
        ..Default::default()
    };
    assert_eq!(run(vec![reply]), Ok("391".to_string()));
}

#[test]
fn headless_prompt_points_to_the_web_tools() {
    let prompt = headless_prompt(&[]);
    assert!(prompt.contains("must come from `web_extract(url)`"));
    assert!(!prompt.contains("`open_tab`"));
}

#[derive(Clone, Default)]
struct RecordingLlm {
    replies: ScriptedLlm,
    seen: Arc<Mutex<Vec<Vec<Value>>>>,
}

impl LlmPort for RecordingLlm {
    fn start(&self, messages: Vec<Value>, sink: ReplySlot) {
        self.seen.lock().unwrap().push(messages.clone());
        if self.replies.0.lock().unwrap().is_empty() {
            return fill_slot(&sink, Err(SCRIPT_ENDED.to_string()));
        }
        self.replies.start(messages, sink);
    }
}

#[test]
fn browser_actions_get_the_web_hint_instead_of_an_approval_denial() {
    let home = tempfile::tempdir().unwrap();
    let paths = AppPaths::at(home.path());
    let llm = RecordingLlm {
        replies: ScriptedLlm::with(vec![tool_reply(
            "open_tab",
            json!({"url": "https://example.com"}),
        )]),
        seen: Arc::default(),
    };
    let outcome = run_task(llm.clone(), &paths, &AgentSettings::default(), false, TASK);
    assert!(outcome.is_err());
    let transcript = serde_json::to_string(&llm.seen.lock().unwrap().last()).unwrap();
    assert!(transcript.contains("web_extract"));
    assert!(!transcript.contains("declined"));
}
