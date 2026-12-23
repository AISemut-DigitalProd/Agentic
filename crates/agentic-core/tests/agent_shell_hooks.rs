#[path = "support/recording_ui.rs"]
mod recording_ui;
#[path = "support/replies.rs"]
mod replies;
#[path = "support/stub_ports.rs"]
mod stub_ports;
#[path = "support/stub_runtime.rs"]
mod stub_runtime;

use std::fs;
use std::path::Path;
use std::time::Instant;

use agentic_core::agent::HookSetup;
use agentic_core::shell_hooks::{ConsentStore, HookEvent, ShellHooks, parse_hooks};
use replies::reply_with_call;
use serde_json::json;
use stub_ports::{Runtime, tool_contents};
use stub_runtime::run_configured;
use tempfile::TempDir;

const TICKS: usize = 12;
const HOOK_CONSENT_TOOL: &str = "agent.shell_hook";
const BLOCK_SCRIPT: &str = "echo 'memory is off limits' >&2\nexit 2\n";
const MARKER_SCRIPT: &str = "touch \"$1\"\n";

fn setup(dir: &TempDir, event_key: &str, script_body: &str, args: &str) -> (HookSetup, String) {
    let script = dir.path().join("hook.sh");
    fs::write(&script, script_body).unwrap();
    let command = format!("sh {} {args}", script.display());
    let config = json!({ event_key: [{"command": command.trim(), "matcher": "memory"}] });
    let hooks = ShellHooks::new(parse_hooks(&config), ConsentStore::new(dir.path()));
    let cwd = dir.path().to_path_buf();
    (HookSetup { hooks, cwd }, command.trim().to_string())
}

fn approve(dir: &TempDir, event: HookEvent, command: &str) {
    ConsentStore::new(dir.path())
        .record(event, command)
        .unwrap();
}

fn run_memory_call(setup: HookSetup) -> Runtime {
    let call = reply_with_call("memory", json!({"op": "list"}));
    run_configured(vec![call], TICKS, |rt| rt.with_shell_hooks(setup)).0
}

#[test]
fn first_use_asks_for_consent_then_blocks() {
    let dir = TempDir::new().unwrap();
    let (hook, command) = setup(&dir, "pre_tool_call", BLOCK_SCRIPT, "");
    let mut rt = run_memory_call(hook);
    let pending = rt.state.pending_approval.clone().unwrap();
    assert_eq!(pending.request.tool, HOOK_CONSENT_TOOL);
    assert_eq!(pending.request.host, command);
    rt.allow_pending(false, Instant::now());
    let observation = tool_contents(&rt)[0].clone();
    assert!(observation.contains("Blocked by a shell hook"));
    assert!(observation.contains("memory is off limits"));
    assert!(ConsentStore::new(dir.path()).is_approved(HookEvent::PreToolCall, &command));
}

#[test]
fn approved_pre_hook_blocks_without_asking() {
    let dir = TempDir::new().unwrap();
    let (hook, command) = setup(&dir, "pre_tool_call", BLOCK_SCRIPT, "");
    approve(&dir, HookEvent::PreToolCall, &command);
    let rt = run_memory_call(hook);
    assert!(rt.state.pending_approval.is_none());
    assert!(tool_contents(&rt)[0].contains("memory is off limits"));
}

#[test]
fn denied_consent_never_runs_the_hook() {
    let dir = TempDir::new().unwrap();
    let marker = dir.path().join("ran");
    let args = marker.display().to_string();
    let (hook, _) = setup(&dir, "pre_tool_call", MARKER_SCRIPT, &args);
    let mut rt = run_memory_call(hook);
    rt.deny_pending(Instant::now());
    assert!(!Path::new(&marker).exists());
}

#[test]
fn post_hook_runs_after_the_tool() {
    let dir = TempDir::new().unwrap();
    let marker = dir.path().join("after");
    let args = marker.display().to_string();
    let (hook, command) = setup(&dir, "post_tool_call", MARKER_SCRIPT, &args);
    approve(&dir, HookEvent::PostToolCall, &command);
    let rt = run_memory_call(hook);
    assert!(marker.exists());
    assert!(!tool_contents(&rt)[0].contains("Blocked"));
}

#[test]
fn runtime_without_hooks_is_unaffected() {
    let call = reply_with_call("memory", json!({"op": "list"}));
    let (rt, _, _) = run_configured(vec![call], TICKS, |rt| rt);
    assert!(rt.state.pending_approval.is_none());
    assert!(!tool_contents(&rt)[0].contains("Blocked"));
}
