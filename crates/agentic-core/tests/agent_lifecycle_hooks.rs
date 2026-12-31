#[path = "support/recording_ui.rs"]
mod recording_ui;
#[path = "support/scripted.rs"]
mod scripted;

use std::fs;
use std::time::Instant;

use agentic_core::agent::HookSetup;
use agentic_core::checkpoint::RunStore;
use agentic_core::settings::AppPaths;
use agentic_core::shell_hooks::{ConsentStore, HookEvent, ShellHooks, parse_hooks};
use scripted::{Scripted, call, drive, scripted};
use serde_json::json;
use tempfile::TempDir;

const DRIVE_TICKS: u32 = 12;
const CONTEXT_SCRIPT: &str = "echo '{\"context\": \"HOUSE RULE: answer briefly\"}'\n";
const BLOCK_SCRIPT: &str = "echo 'run the tests first' >&2\nexit 2\n";
const ALLOW_SCRIPT: &str = "exit 0\n";
const BLOCK_NOTICE: &str = "refused to let you finish";

fn hooked(dir: &TempDir, event: HookEvent, script_body: &str) -> HookSetup {
    let script = dir.path().join("hook.sh");
    fs::write(&script, script_body).unwrap();
    let command = format!("sh {}", script.display());
    let config = json!({ event.as_str(): [{"command": command}] });
    let store = ConsentStore::new(dir.path());
    store.record(event, &command).unwrap();
    HookSetup {
        hooks: ShellHooks::new(parse_hooks(&config), store),
        cwd: dir.path().to_path_buf(),
    }
}

fn runtime_with(setup: HookSetup, done_replies: usize) -> Scripted {
    let replies = (0..done_replies)
        .map(|_| call("done", json!({"summary": "all done"})))
        .collect();
    scripted(replies).0.with_shell_hooks(setup)
}

fn blocked_count(rt: &Scripted) -> usize {
    rt.state
        .messages
        .iter()
        .filter(|message| message["role"] == "tool")
        .filter(|message| message["content"].as_str().unwrap().contains(BLOCK_NOTICE))
        .count()
}

#[test]
fn session_start_hook_adds_context_to_the_prompt() {
    let dir = TempDir::new().unwrap();
    let mut rt = runtime_with(hooked(&dir, HookEvent::SessionStart, CONTEXT_SCRIPT), 0);
    rt.start("", "write a note", Instant::now());
    let prompt = rt.state.messages[0]["content"].as_str().unwrap();
    assert!(prompt.contains("HOUSE RULE: answer briefly"));
}

#[test]
fn stop_hook_sends_stderr_back_and_bounds_retries() {
    let dir = TempDir::new().unwrap();
    let mut rt = runtime_with(hooked(&dir, HookEvent::Stop, BLOCK_SCRIPT), 4);
    let now = Instant::now();
    rt.start("", "finish up", now);
    drive(&mut rt, now, DRIVE_TICKS);
    assert_eq!(blocked_count(&rt), 2);
    let reason = rt.state.messages.iter().any(|message| {
        message["content"]
            .as_str()
            .is_some_and(|text| text.contains("run the tests first"))
    });
    assert!(reason);
    assert!(!rt.state.running);
    assert_eq!(rt.state.final_answer.as_deref(), Some("all done"));
}

#[test]
fn stop_hook_that_allows_does_not_delay_the_answer() {
    let dir = TempDir::new().unwrap();
    let mut rt = runtime_with(hooked(&dir, HookEvent::Stop, ALLOW_SCRIPT), 1);
    let now = Instant::now();
    rt.start("", "finish up", now);
    drive(&mut rt, now, DRIVE_TICKS);
    assert_eq!(blocked_count(&rt), 0);
    assert_eq!(rt.state.final_answer.as_deref(), Some("all done"));
}

#[test]
fn unapproved_stop_hook_never_runs() {
    let dir = TempDir::new().unwrap();
    let setup = hooked(&dir, HookEvent::Stop, BLOCK_SCRIPT);
    let fresh_home = TempDir::new().unwrap();
    let setup = HookSetup {
        hooks: ShellHooks::new(
            parse_hooks(&json!({"stop": [{"command": "sh nothing.sh"}]})),
            ConsentStore::new(fresh_home.path()),
        ),
        cwd: setup.cwd,
    };
    let mut rt = runtime_with(setup, 1);
    let now = Instant::now();
    rt.start("", "finish up", now);
    drive(&mut rt, now, DRIVE_TICKS);
    assert_eq!(blocked_count(&rt), 0);
}

#[test]
fn resume_with_task_continues_the_saved_run_with_new_text() {
    let dir = TempDir::new().unwrap();
    let store = RunStore::at(AppPaths::at(dir.path()).runs_dir());
    let (rt, _) = scripted(vec![call("done", json!({"summary": "first"}))]);
    let mut rt = rt.with_run_store(store.clone());
    let now = Instant::now();
    rt.start("", "original task", now);
    drive(&mut rt, now, 3);
    let path = store.latest().unwrap();
    let (fresh, _) = scripted(vec![]);
    let mut fresh = fresh.with_run_store(store);
    assert!(fresh.resume_run_with_task(&path, "follow up", now));
    assert!(fresh.state.running);
    assert_eq!(fresh.state.task, "follow up");
    assert_eq!(fresh.state.run_file, Some(path));
    let last = fresh.state.messages.last().unwrap();
    assert_eq!(last["content"], "follow up");
    assert!(fresh.state.messages.len() > 2);
}

#[test]
fn resume_with_task_rejects_unknown_runs() {
    let dir = TempDir::new().unwrap();
    let store = RunStore::at(AppPaths::at(dir.path()).runs_dir());
    let (rt, _) = scripted(vec![]);
    let mut rt = rt.with_run_store(store.clone());
    let missing = store.dir().join("run-1.json");
    assert!(!rt.resume_run_with_task(&missing, "again", Instant::now()));
    assert!(!rt.state.running);
}
