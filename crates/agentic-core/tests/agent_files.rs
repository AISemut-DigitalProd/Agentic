#[path = "support/file_support.rs"]
mod file_support;
#[path = "support/recording_ui.rs"]
mod recording_ui;
#[path = "support/replies.rs"]
mod replies;
#[path = "support/stub_ports.rs"]
mod stub_ports;
#[path = "support/stub_runtime.rs"]
mod stub_runtime;

use std::fs;
use std::time::Instant;

use agentic_core::agent::FILES_UNAVAILABLE;
use agentic_core::llm::ChatReply;
use file_support::FileSandbox;
use recording_ui::RecordingUi;
use replies::{reply_with_call, text_reply};
use serde_json::json;
use stub_ports::{Runtime, tool_contents};
use stub_runtime::run_configured;

const TICKS: usize = 12;

fn run_with_files(sandbox: &FileSandbox, replies: Vec<ChatReply>) -> (Runtime, RecordingUi) {
    let tools = sandbox.tools.clone();
    let (rt, ui, _) = run_configured(replies, TICKS, |rt| rt.with_files(tools));
    (rt, ui)
}

#[test]
fn read_file_runs_without_approval_and_marks_verified() {
    let sandbox = FileSandbox::new();
    sandbox.tools.write_file("a.txt", "halo").unwrap();
    let call = reply_with_call("read_file", json!({"path": "a.txt"}));
    let (rt, ui) = run_with_files(&sandbox, vec![call]);
    assert_eq!(
        tool_contents(&rt)[0],
        "<untrusted_file>\n1: halo\n\n</untrusted_file>"
    );
    assert!(rt.state.verified);
    assert!(ui.lines().contains(&"📖 read_file: a.txt".to_string()));
}

#[test]
fn read_file_escape_reports_error_without_verifying() {
    let sandbox = FileSandbox::new();
    let call = reply_with_call("read_file", json!({"path": "../../etc/passwd"}));
    let (rt, _) = run_with_files(&sandbox, vec![call]);
    assert_eq!(
        tool_contents(&rt)[0],
        "Error: Access denied: path must stay inside the workspace."
    );
    assert!(!rt.state.verified);
}

#[test]
fn write_file_waits_for_approval_then_writes() {
    let sandbox = FileSandbox::new();
    let call = reply_with_call("write_file", json!({"path": "out.txt", "content": "isi"}));
    let (mut rt, _) = run_with_files(&sandbox, vec![call]);
    assert!(rt.state.pending_approval.is_some());
    assert!(!sandbox.tools.workspace.join("out.txt").exists());
    rt.allow_pending(false, Instant::now());
    let written = fs::read_to_string(sandbox.tools.workspace.join("out.txt")).unwrap();
    assert_eq!(written, "isi");
}

#[test]
fn find_files_needs_approval_and_lists_only_allowed_roots() {
    let sandbox = FileSandbox::new();
    let report = sandbox.home().join("Documents/laporan.txt");
    fs::write(&report, "x").unwrap();
    fs::write(sandbox.outside().join("laporan-luar.txt"), "x").unwrap();
    let call = reply_with_call("find_files", json!({"query": "laporan"}));
    let (mut rt, _) = run_with_files(&sandbox, vec![call, text_reply("selesai")]);
    assert!(rt.state.pending_approval.is_some());
    rt.allow_pending(false, Instant::now());
    assert_eq!(
        tool_contents(&rt)[0],
        format!("[file] {}", report.display())
    );
}

#[test]
fn list_workspace_files_uses_run_session() {
    let sandbox = FileSandbox::new();
    let call = reply_with_call("list_workspace_files", json!({}));
    let (rt, ui) = run_with_files(&sandbox, vec![call]);
    assert_eq!(rt.session_id(), "adhoc");
    assert_eq!(tool_contents(&rt)[0], "[]");
    assert!(rt.state.verified);
    assert!(
        ui.lines()
            .contains(&"📂 list_workspace_files: 0 file(s)".to_string())
    );
}

#[test]
fn file_tools_report_when_unconfigured() {
    let call = reply_with_call("list_dir", json!({}));
    let (rt, _, _) = run_configured(vec![call], TICKS, |rt| rt);
    assert_eq!(tool_contents(&rt)[0], format!("Error: {FILES_UNAVAILABLE}"));
}

#[test]
fn organize_files_waits_for_approval_then_moves_without_deleting() {
    let sandbox = FileSandbox::new();
    let source = sandbox.home().join("Downloads/invoice.pdf");
    fs::write(&source, "pdf").unwrap();
    let call = reply_with_call(
        "organize_files",
        json!({"action": "move", "from": "Downloads/invoice.pdf", "to": "Documents/invoice.pdf"}),
    );
    let (mut rt, ui) = run_with_files(&sandbox, vec![call]);
    assert!(rt.state.pending_approval.is_some());
    assert!(source.exists());
    rt.allow_pending(false, Instant::now());
    assert!(!source.exists());
    assert!(sandbox.home().join("Documents/invoice.pdf").exists());
    assert!(ui.lines().contains(&"🗂 organize_files: move".to_string()));
}

#[test]
fn export_download_copies_a_workspace_file_into_home_downloads() {
    let sandbox = FileSandbox::new();
    sandbox.tools.write_file("report.md", "# hasil").unwrap();
    let call = reply_with_call("export_download", json!({"path": "report.md"}));
    let (rt, ui) = run_with_files(&sandbox, vec![call]);
    let saved = sandbox.home().join("Downloads/report.md");
    assert_eq!(
        tool_contents(&rt)[0],
        format!("Exported to Downloads: {}", saved.display())
    );
    assert_eq!(fs::read_to_string(saved).unwrap(), "# hasil");
    assert!(
        ui.lines()
            .contains(&"⬇ export_download: report.md".to_string())
    );
}
