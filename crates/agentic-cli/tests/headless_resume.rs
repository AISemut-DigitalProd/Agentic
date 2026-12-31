use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

use agentic_cli::drive::run_task_probed;
use agentic_cli::resume_target::{NO_RUN_TO_RESUME, ResumeTarget};
use agentic_cli::run_options::RunOptions;
use agentic_cli::run_probe::RunProbe;
use agentic_core::agent::{LlmPort, ReplySlot, fill_slot};
use agentic_core::checkpoint::RunStore;
use agentic_core::llm::{ChatReply, ToolCall};
use agentic_core::settings::{AgentSettings, AppPaths};
use serde_json::{Value, json};

#[derive(Clone, Default)]
struct ScriptedLlm {
    replies: Arc<Mutex<VecDeque<ChatReply>>>,
    seen: Arc<Mutex<Vec<Vec<Value>>>>,
}

impl LlmPort for ScriptedLlm {
    fn start(&self, messages: Vec<Value>, sink: ReplySlot) {
        self.seen.lock().unwrap().push(messages);
        if let Some(reply) = self.replies.lock().unwrap().pop_front() {
            fill_slot(&sink, Ok(reply));
        }
    }
}

fn done_reply(summary: &str) -> ChatReply {
    ChatReply {
        tool_calls: vec![ToolCall {
            id: "call_0".into(),
            name: "done".into(),
            arguments: json!({"summary": summary}),
        }],
        model: "scripted".into(),
        used_native_tools: true,
        ..Default::default()
    }
}

fn llm_with(replies: Vec<ChatReply>) -> ScriptedLlm {
    ScriptedLlm {
        replies: Arc::new(Mutex::new(replies.into())),
        seen: Arc::default(),
    }
}

fn run(
    paths: &AppPaths,
    llm: ScriptedLlm,
    resume: Option<ResumeTarget>,
    task: &str,
) -> Result<String, String> {
    run_task_probed(
        llm,
        paths,
        &AgentSettings::default(),
        RunOptions {
            resume,
            ..RunOptions::new(false)
        },
        task,
        &RunProbe::default(),
    )
}

#[test]
fn continue_reloads_the_latest_run_and_sends_the_new_task() {
    let home = tempfile::tempdir().unwrap();
    let paths = AppPaths::at(home.path());
    let first = run(
        &paths,
        llm_with(vec![done_reply("first answer")]),
        None,
        "first task",
    );
    assert_eq!(first, Ok("first answer".to_string()));
    let llm = llm_with(vec![done_reply("second answer")]);
    let second = run(
        &paths,
        llm.clone(),
        Some(ResumeTarget::Latest),
        "second task",
    );
    assert_eq!(second, Ok("second answer".to_string()));
    let transcript = serde_json::to_string(&llm.seen.lock().unwrap()[0]).unwrap();
    assert!(transcript.contains("first task"));
    assert!(transcript.contains("second task"));
}

#[test]
fn resume_by_id_continues_that_run() {
    let home = tempfile::tempdir().unwrap();
    let paths = AppPaths::at(home.path());
    run(
        &paths,
        llm_with(vec![done_reply("one")]),
        None,
        "alpha task",
    )
    .unwrap();
    let store = RunStore::at(paths.runs_dir());
    let id = store.runs()[0].id();
    let llm = llm_with(vec![done_reply("two")]);
    let outcome = run(&paths, llm.clone(), Some(ResumeTarget::Id(id)), "beta task");
    assert_eq!(outcome, Ok("two".to_string()));
    let transcript = serde_json::to_string(&llm.seen.lock().unwrap()[0]).unwrap();
    assert!(transcript.contains("alpha task") && transcript.contains("beta task"));
    assert_eq!(store.runs().len(), 1);
}

#[test]
fn resuming_an_unknown_run_fails_without_calling_the_model() {
    let home = tempfile::tempdir().unwrap();
    let paths = AppPaths::at(home.path());
    let llm = llm_with(vec![done_reply("never")]);
    let outcome = run(
        &paths,
        llm.clone(),
        Some(ResumeTarget::Id("run-404".into())),
        "task",
    );
    assert_eq!(outcome, Err(format!("{NO_RUN_TO_RESUME}run-404")));
    assert!(llm.seen.lock().unwrap().is_empty());
}

#[test]
fn continue_without_any_saved_run_fails() {
    let home = tempfile::tempdir().unwrap();
    let paths = AppPaths::at(home.path());
    let outcome = run(&paths, llm_with(vec![]), Some(ResumeTarget::Latest), "task");
    assert_eq!(outcome, Err(format!("{NO_RUN_TO_RESUME}latest")));
}

#[test]
fn fork_copies_history_into_a_new_run_and_leaves_the_original_unchanged() {
    let home = tempfile::tempdir().unwrap();
    let paths = AppPaths::at(home.path());
    run(
        &paths,
        llm_with(vec![done_reply("one")]),
        None,
        "alpha task",
    )
    .unwrap();
    let store = RunStore::at(paths.runs_dir());
    let original = store.runs()[0].clone();
    let original_bytes = std::fs::read(&original.path).unwrap();
    let llm = llm_with(vec![done_reply("two")]);
    let outcome = run(
        &paths,
        llm.clone(),
        Some(ResumeTarget::Fork(original.id())),
        "beta task",
    );
    assert_eq!(outcome, Ok("two".to_string()));
    let transcript = serde_json::to_string(&llm.seen.lock().unwrap()[0]).unwrap();
    assert!(transcript.contains("alpha task") && transcript.contains("beta task"));
    assert_eq!(std::fs::read(&original.path).unwrap(), original_bytes);
    let runs = store.runs();
    assert_eq!(runs.len(), 2);
    assert!(runs.iter().any(|summary| summary.id() != original.id()));
}

#[test]
fn forking_an_unknown_run_fails_without_calling_the_model() {
    let home = tempfile::tempdir().unwrap();
    let paths = AppPaths::at(home.path());
    let llm = llm_with(vec![done_reply("never")]);
    let outcome = run(
        &paths,
        llm.clone(),
        Some(ResumeTarget::Fork("run-404".into())),
        "task",
    );
    assert_eq!(outcome, Err(format!("{NO_RUN_TO_RESUME}run-404")));
    assert!(llm.seen.lock().unwrap().is_empty());
}
