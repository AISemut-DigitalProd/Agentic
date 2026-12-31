#![allow(dead_code)]

#[path = "support/recording_ui.rs"]
mod recording_ui;
#[path = "support/replies.rs"]
mod replies;
#[path = "support/stub_ports.rs"]
mod stub_ports;

use std::sync::mpsc::channel;
use std::time::Instant;

use agentic_core::agent::AgentRuntime;
use agentic_core::approval::Approvals;
use agentic_core::mcp::McpTool;
use agentic_core::settings::AppPaths;
use agentic_core::tool_registry::{Admission, LiveTools};
use recording_ui::RecordingUi;
use replies::reply_with_call;
use serde_json::{Value, json};
use stub_ports::{PageStub, QueueLlm, Runtime, tool_contents};
use tempfile::{TempDir, tempdir};

const TICKS: usize = 12;
const AUDIT_TAIL: usize = 20;
const SERVER: &str = "files";
const LABEL: &str = "mcp.files.read_file";

fn remote_tool() -> McpTool {
    McpTool {
        name: "read_file".into(),
        description: String::new(),
        input_schema: json!({
            "type": "object",
            "properties": {"path": {"type": "string"}},
            "required": ["path"]
        }),
    }
}

fn audited_runtime(replies: Vec<agentic_core::llm::ChatReply>) -> (Runtime, Approvals, TempDir) {
    let dir = tempdir().unwrap();
    let approvals = Approvals::from_paths(&AppPaths::at(dir.path()), false);
    let llm = QueueLlm::default();
    llm.0.lock().unwrap().extend(replies);
    let (_sender, receiver) = channel();
    let mut rt = AgentRuntime::new(PageStub, llm, RecordingUi::default(), receiver)
        .with_approvals(approvals.clone());
    let now = Instant::now();
    rt.start("SYS", "task", now);
    for _ in 0..TICKS {
        rt.tick(now);
    }
    (rt, approvals, dir)
}

fn audited(approvals: &Approvals, tool: &str) -> Vec<Value> {
    approvals
        .audit
        .tail(AUDIT_TAIL)
        .into_iter()
        .filter(|entry| entry["tool"] == tool)
        .collect()
}

#[test]
fn successful_read_only_calls_are_audited() {
    let (rt, approvals, _dir) = audited_runtime(vec![reply_with_call("list_tabs", json!({}))]);
    assert_eq!(tool_contents(&rt).len(), 1);
    let entries = audited(&approvals, "list_tabs");
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0]["ok"], true);
    assert_eq!(entries[0]["approved"], false);
}

#[test]
fn live_mcp_tools_reject_bad_arguments_before_consent() {
    let dir = tempdir().unwrap();
    let approvals = Approvals::from_paths(&AppPaths::at(dir.path()), false);
    let llm = QueueLlm::default();
    llm.0.lock().unwrap().extend([reply_with_call(
        "mcp",
        json!({"server": SERVER, "tool": "read_file", "arguments": {"path": ["a"]}}),
    )]);
    let (_sender, receiver) = channel();
    let mut rt = AgentRuntime::new(PageStub, llm, RecordingUi::default(), receiver)
        .with_approvals(approvals.clone());
    rt.live_tools().register_mcp_tools(SERVER, &[remote_tool()]);
    let now = Instant::now();
    rt.start("SYS", "task", now);
    for _ in 0..TICKS {
        rt.tick(now);
    }
    assert!(rt.state.pending_approval.is_none());
    assert!(tool_contents(&rt)[0].contains("must be string"));
    let entries = audited(&approvals, LABEL);
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0]["ok"], false);
}

#[test]
fn live_tools_validate_registered_schemas_only() {
    let live = LiveTools::default();
    assert_eq!(live.admit(LABEL, &json!({})), Admission::Unregistered);
    live.register_mcp_tools(SERVER, &[remote_tool()]);
    assert!(matches!(
        live.admit(LABEL, &json!({})),
        Admission::Rejected(_)
    ));
    assert!(matches!(
        live.admit(LABEL, &json!({"path": "a"})),
        Admission::Ready { .. }
    ));
}

#[test]
fn live_tools_share_registrations_between_clones() {
    let live = LiveTools::default();
    let shared = live.clone();
    shared.register_mcp_tools(SERVER, &[remote_tool()]);
    assert!(matches!(
        live.admit(LABEL, &json!({})),
        Admission::Rejected(_)
    ));
}
