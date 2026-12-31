#[path = "support/file_support.rs"]
mod file_support;
#[path = "support/process_harness.rs"]
mod process_harness;
#[path = "support/recording_ui.rs"]
mod recording_ui;
#[path = "support/replies.rs"]
mod replies;
#[path = "support/stub_ports.rs"]
mod stub_ports;

use std::sync::mpsc::channel;
use std::time::Instant;

use agentic_core::agent::{AgentRuntime, PROCESS_NO_NEW_OUTPUT, PROCESS_UNAVAILABLE};
use agentic_core::approval::Approvals;
use agentic_core::background_process::MAX_BACKGROUND_PROCESSES;
use agentic_core::llm::ChatReply;
use agentic_core::safety::unfence;
use file_support::FileSandbox;
use process_harness::{allowing, run_ticks, session};
use recording_ui::RecordingUi;
use replies::{reply_with_call, text_reply};
use serde_json::json;
use stub_ports::{PageStub, QueueLlm, tool_contents};

const TICKS: usize = 12;
const SECRET_LINE: &str = "GITHUB_TOKEN=ghp_abcdefghijklmnop1234567890";
const SECRET_BODY: &str = "ghp_abcdefghijklmnop1234567890";

fn start_call() -> ChatReply {
    start_call_for("npm run dev")
}

fn start_call_for(command: &str) -> ChatReply {
    reply_with_call("shell_start", json!({"command": command}))
}

fn poll_call() -> ChatReply {
    reply_with_call("shell_output", json!({"handle": "proc-1"}))
}

#[test]
fn start_returns_a_handle_and_launches_the_command() {
    let mut session = session(vec![start_call(), text_reply("ok")], allowing(), false);
    run_ticks(&mut session);
    assert_eq!(session.world.lock().unwrap().launched, ["npm run dev"]);
    assert!(tool_contents(&session.rt)[0].contains("proc-1"));
}

#[test]
fn poll_returns_new_output_fenced_and_redacted_then_nothing() {
    let replies = vec![start_call(), poll_call(), poll_call(), text_reply("ok")];
    let mut session = session(replies, allowing(), false);
    session.world.lock().unwrap().pending_output = format!("ready\n{SECRET_LINE}\n");
    run_ticks(&mut session);
    let tools = tool_contents(&session.rt);
    assert!(tools[1].contains("[running]"));
    assert!(unfence(&tools[1]).contains("ready"));
    assert!(tools[1].contains("shell_output"));
    assert!(!tools[1].contains(SECRET_BODY));
    assert!(tools[2].contains(PROCESS_NO_NEW_OUTPUT));
}

#[test]
fn poll_reports_the_real_exit_code() {
    let mut session = session(
        vec![start_call(), poll_call(), text_reply("ok")],
        allowing(),
        false,
    );
    session.world.lock().unwrap().exit = Some(Some(7));
    run_ticks(&mut session);
    assert!(tool_contents(&session.rt)[1].contains("exited with code 7"));
}

#[test]
fn kill_stops_the_process_and_reports_it() {
    let kill = reply_with_call("shell_kill", json!({"handle": "proc-1"}));
    let mut session = session(
        vec![start_call(), kill, text_reply("ok")],
        allowing(),
        false,
    );
    run_ticks(&mut session);
    assert_eq!(session.world.lock().unwrap().killed, 1);
    assert!(tool_contents(&session.rt)[1].contains("killed on request"));
}

#[test]
fn listing_shows_this_runs_processes_and_unknown_handles_error() {
    let list = reply_with_call("shell_output", json!({}));
    let unknown = reply_with_call("shell_output", json!({"handle": "proc-9"}));
    let replies = vec![start_call(), list, unknown, text_reply("ok")];
    let mut session = session(replies, allowing(), false);
    run_ticks(&mut session);
    let tools = tool_contents(&session.rt);
    assert!(tools[1].contains("proc-1 [running] npm run dev"));
    assert!(tools[2].starts_with("Error: No background process has the handle proc-9"));
}

#[test]
fn finishing_the_run_kills_the_process() {
    let done = reply_with_call("done", json!({"summary": "finished"}));
    let mut session = session(vec![start_call(), done], allowing(), false);
    run_ticks(&mut session);
    assert!(!session.rt.state.running);
    assert_eq!(session.world.lock().unwrap().killed, 1);
}

#[test]
fn starting_a_new_run_kills_leftover_processes() {
    let mut session = session(vec![start_call(), text_reply("ok")], allowing(), false);
    run_ticks(&mut session);
    session.rt.start("SYS", "next task", Instant::now());
    assert_eq!(session.world.lock().unwrap().killed, 1);
}

#[test]
fn start_waits_for_approval_and_a_denial_never_launches() {
    let replies = vec![start_call(), text_reply("ok")];
    let mut session = session(replies, Approvals::default().headless(), false);
    run_ticks(&mut session);
    assert!(session.rt.state.pending_approval.is_some());
    assert!(session.world.lock().unwrap().launched.is_empty());
    session.rt.deny_pending(Instant::now());
    run_ticks(&mut session);
    assert!(session.world.lock().unwrap().launched.is_empty());
}

#[test]
fn approval_lets_the_start_through() {
    let mut session = session(
        vec![start_call(), text_reply("ok")],
        Approvals::default(),
        false,
    );
    run_ticks(&mut session);
    session.rt.allow_pending(false, Instant::now());
    run_ticks(&mut session);
    assert_eq!(session.world.lock().unwrap().launched.len(), 1);
}

#[test]
fn plan_mode_refuses_starting_a_process() {
    let mut session = session(vec![start_call(), text_reply("ok")], allowing(), true);
    run_ticks(&mut session);
    assert!(session.world.lock().unwrap().launched.is_empty());
    assert!(tool_contents(&session.rt)[0].contains("Plan mode is read-only"));
}

#[test]
fn the_concurrent_process_limit_is_enforced() {
    let mut replies: Vec<ChatReply> = (0..=MAX_BACKGROUND_PROCESSES)
        .map(|index| start_call_for(&format!("npm run dev -- --port {index}")))
        .collect();
    replies.push(text_reply("ok"));
    let mut session = session(replies, allowing(), false);
    run_ticks(&mut session);
    let tools = tool_contents(&session.rt);
    assert_eq!(
        session.world.lock().unwrap().launched.len(),
        MAX_BACKGROUND_PROCESSES
    );
    assert!(tools[MAX_BACKGROUND_PROCESSES].starts_with("Error: At most"));
}

#[test]
fn without_a_registry_the_tools_report_unavailable() {
    let (_sender, receiver) = channel();
    let llm = QueueLlm::default();
    llm.0
        .lock()
        .unwrap()
        .extend([start_call(), text_reply("ok")]);
    let mut rt = AgentRuntime::new(PageStub, llm, RecordingUi::default(), receiver)
        .with_files(FileSandbox::new().tools)
        .with_approvals(allowing());
    rt.start("SYS", "task", Instant::now());
    for _ in 0..TICKS {
        rt.tick(Instant::now());
    }
    assert!(tool_contents(&rt)[0].contains(PROCESS_UNAVAILABLE));
}
