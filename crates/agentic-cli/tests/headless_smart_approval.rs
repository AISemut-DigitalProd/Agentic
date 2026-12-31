use std::collections::VecDeque;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use agentic_cli::drive::run_task_probed;
use agentic_cli::run_options::RunOptions;
use agentic_cli::run_probe::RunProbe;
use agentic_core::agent::{LlmPort, ReplySlot, SmartApproval, fill_slot};
use agentic_core::approval::ApprovalJudge;
use agentic_core::llm::{ChatReply, ToolCall};
use agentic_core::settings::{AgentSettings, AppPaths};
use serde_json::{Value, json};

const SCRIPTED_MODEL: &str = "scripted";
const TASK: &str = "run a snippet";
const QUESTION: &str = "which page?";
const SUMMARY: &str = "finished";

#[derive(Clone)]
struct ScriptedLlm(Arc<Mutex<VecDeque<ChatReply>>>);

impl LlmPort for ScriptedLlm {
    fn start(&self, _messages: Vec<Value>, sink: ReplySlot) {
        if let Some(reply) = self.0.lock().unwrap().pop_front() {
            fill_slot(&sink, Ok(reply));
        }
    }
}

struct CountingJudge {
    answer: &'static str,
    calls: Arc<AtomicUsize>,
}

impl ApprovalJudge for CountingJudge {
    fn judge(&self, _system_prompt: &str, _user_prompt: &str) -> Result<String, String> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        Ok(self.answer.to_string())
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

struct Outcome {
    result: Result<String, String>,
    judge_calls: usize,
}

fn run_with_judge(answer: &'static str, replies: Vec<ChatReply>) -> Outcome {
    let home = tempfile::tempdir().unwrap();
    let paths = AppPaths::at(home.path());
    let calls = Arc::new(AtomicUsize::new(0));
    let smart = SmartApproval {
        judge: Arc::new(CountingJudge {
            answer,
            calls: calls.clone(),
        }),
        operator_policy: String::new(),
    };
    let result = run_task_probed(
        ScriptedLlm(Arc::new(Mutex::new(replies.into()))),
        &paths,
        &AgentSettings::default(),
        RunOptions {
            smart: Some(smart),
            ..RunOptions::new(false)
        },
        TASK,
        &RunProbe::default(),
    );
    Outcome {
        result,
        judge_calls: calls.load(Ordering::SeqCst),
    }
}

fn code_then_done() -> Vec<ChatReply> {
    vec![
        tool_reply("execute_python", json!({"code": "print(1)"})),
        tool_reply("done", json!({"summary": SUMMARY})),
        tool_reply("done", json!({"summary": SUMMARY})),
    ]
}

fn click_then_ask() -> Vec<ChatReply> {
    vec![
        tool_reply("click", json!({"ref": "e1"})),
        tool_reply("ask_user", json!({"question": QUESTION})),
    ]
}

#[test]
fn an_approving_judge_lets_code_run_without_the_yes_flag() {
    let outcome = run_with_judge("APPROVE", code_then_done());
    assert_eq!(outcome.result, Ok(SUMMARY.to_string()));
    assert_eq!(outcome.judge_calls, 1);
}

#[test]
fn a_denying_judge_leaves_the_code_unrun() {
    let outcome = run_with_judge("DENY", code_then_done());
    assert_eq!(outcome.judge_calls, 1);
    assert_ne!(outcome.result, Ok(SUMMARY.to_string()));
}

#[test]
fn an_escalating_judge_leaves_the_code_unrun() {
    let outcome = run_with_judge("ESCALATE", code_then_done());
    assert_eq!(outcome.judge_calls, 1);
    assert_ne!(outcome.result, Ok(SUMMARY.to_string()));
}

#[test]
fn browser_actions_are_never_sent_to_the_judge() {
    let outcome = run_with_judge("APPROVE", click_then_ask());
    assert_eq!(outcome.judge_calls, 0);
    assert!(outcome.result.unwrap_err().contains(QUESTION));
}
