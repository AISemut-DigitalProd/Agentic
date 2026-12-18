use std::time::Duration;

use agentic_core::approval::{AUDIT_TAIL_BYTES, ApprovalStore, AuditEntry, AuditLog, Risk};
use tempfile::tempdir;

const HOST: &str = "example.com";
const TOOL: &str = "browser.click";

fn entry(tool: &str) -> AuditEntry<'_> {
    AuditEntry {
        tool,
        risk: Risk::Write,
        approved: true,
        ok: true,
        elapsed: Duration::from_millis(5),
    }
}

#[test]
fn forget_all_drops_every_saved_rule() {
    let dir = tempdir().unwrap();
    let store = ApprovalStore::at(dir.path().join("approvals.json"));
    store.remember(TOOL, HOST, true).unwrap();
    store.remember("browser.type", HOST, true).unwrap();
    store.forget_all().unwrap();
    assert!(store.rules().is_empty());
    store.forget_all().unwrap();
}

#[test]
fn audit_tail_returns_newest_entries_first() {
    let dir = tempdir().unwrap();
    let log = AuditLog::at(dir.path().join("audit.jsonl"));
    for tool in ["first", "second", "third"] {
        log.record(entry(tool));
    }
    let tail = log.tail(2);
    let tools: Vec<&str> = tail.iter().filter_map(|row| row["tool"].as_str()).collect();
    assert_eq!(tools, ["third", "second"]);
}

#[test]
fn audit_tail_skips_the_partial_first_line_of_a_large_log() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("audit.jsonl");
    let filler = format!(
        "{{\"tool\":\"{}\"}}\n",
        "x".repeat(AUDIT_TAIL_BYTES as usize)
    );
    std::fs::write(&path, filler).unwrap();
    let log = AuditLog::at(path);
    log.record(entry("latest"));
    let tail = log.tail(40);
    assert_eq!(tail.len(), 1);
    assert_eq!(tail[0]["tool"], "latest");
}
