#[path = "support/recording_ui.rs"]
mod recording_ui;
#[path = "support/replies.rs"]
mod replies;
#[path = "support/stub_ports.rs"]
mod stub_ports;
#[path = "support/stub_runtime.rs"]
mod stub_runtime;

use std::time::Instant;

use agentic_core::agent::MCP_UNAVAILABLE;
use agentic_core::llm::ChatReply;
use agentic_core::mcp::McpConfig;
use agentic_core::settings::AppPaths;
use recording_ui::RecordingUi;
use replies::{reply_with_call, text_reply};
use serde_json::json;
use stub_ports::{Runtime, tool_contents};
use stub_runtime::run_configured;
use tempfile::TempDir;

const TICKS: usize = 12;

fn config() -> (TempDir, McpConfig) {
    let dir = TempDir::new().unwrap();
    let cfg = McpConfig::new(AppPaths::at(dir.path()).mcp_file());
    (dir, cfg)
}

fn run(cfg: &McpConfig, replies: Vec<ChatReply>) -> (Runtime, RecordingUi) {
    let cfg = cfg.clone();
    let (rt, ui, _) = run_configured(replies, TICKS, |rt| rt.with_mcp_config(cfg));
    (rt, ui)
}

#[test]
fn install_mcp_waits_for_approval_then_writes_config() {
    let (_dir, cfg) = config();
    let install = reply_with_call(
        "install_mcp",
        json!({"name": "Seq Think", "command": "npx", "args": ["-y", "seq"]}),
    );
    let (mut rt, ui) = run(&cfg, vec![install]);
    assert!(rt.state.pending_approval.is_some());
    assert!(cfg.servers().is_empty());
    rt.allow_pending(false, Instant::now());
    assert_eq!(cfg.find_enabled("seq-think").unwrap().args, ["-y", "seq"]);
    assert!(tool_contents(&rt)[0].starts_with("MCP server 'seq-think' installed to mcp.json"));
    assert!(
        ui.lines()
            .contains(&"🔌 MCP server 'seq-think' berhasil di-install ke mcp.json".to_string())
    );
}

#[test]
fn remove_mcp_waits_for_approval_then_deletes_entry() {
    let (_dir, cfg) = config();
    let install = reply_with_call("install_mcp", json!({"name": "fs", "command": "uvx"}));
    let (mut rt, _) = run(&cfg, vec![install]);
    rt.allow_pending(false, Instant::now());
    let remove = reply_with_call("remove_mcp", json!({"name": "fs"}));
    let (mut rt, _) = run(&cfg, vec![remove]);
    assert_eq!(cfg.servers().len(), 1);
    rt.allow_pending(false, Instant::now());
    assert!(cfg.servers().is_empty());
    assert_eq!(tool_contents(&rt)[0], "MCP server 'fs' berhasil dihapus.");
}

#[test]
fn install_errors_are_reported_to_the_model() {
    let (_dir, cfg) = config();
    let bad = reply_with_call(
        "install_mcp",
        json!({"name": "web", "url": "http://x.test"}),
    );
    let (mut rt, _) = run(&cfg, vec![bad]);
    rt.allow_pending(false, Instant::now());
    assert_eq!(
        tool_contents(&rt)[0],
        "Failed to install MCP 'web': MCP endpoints require HTTPS or loopback HTTP"
    );
}

#[test]
fn missing_config_reports_unavailable() {
    let remove = reply_with_call("remove_mcp", json!({"name": "fs"}));
    let (mut rt, _, _) = run_configured(vec![remove, text_reply("")], TICKS, |rt| rt);
    rt.allow_pending(false, Instant::now());
    assert_eq!(
        tool_contents(&rt)[0],
        format!("Failed to delete MCP 'fs': {MCP_UNAVAILABLE}")
    );
}
