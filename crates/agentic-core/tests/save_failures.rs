#[allow(dead_code)]
#[path = "support/recording_ui.rs"]
mod recording_ui;
#[allow(dead_code)]
#[path = "support/replies.rs"]
mod replies;
#[allow(dead_code)]
#[path = "support/stub_ports.rs"]
mod stub_ports;
#[allow(dead_code)]
#[path = "support/stub_runtime.rs"]
mod stub_runtime;

use std::fs;
use std::time::Duration;

use agentic_core::agent::{EPISODE_SAVE_STAGE, MEMORY_SAVE_STAGE, RUN_SAVE_STAGE};
use agentic_core::approval::{AUDIT_LOG_STAGE, AuditEntry, AuditLog, Risk};
use agentic_core::checkpoint::RunStore;
use agentic_core::diagnostics::{ai_log_path, set_log_dir};
use agentic_core::harness::{HarnessLibrary, LIBRARY_SAVE_STAGE, save_library_at};
use agentic_core::memory::MemoryStore;
use agentic_core::skills::{LEDGER_SAVE_STAGE, SkillLibrary};
use agentic_core::usage::{STATS_SAVE_STAGE, TokenStats};
use replies::reply_with_call;
use serde_json::json;
use stub_runtime::run_configured;
use tempfile::TempDir;

const TICKS: usize = 12;
const INPUT_TOKENS: u64 = 1;
const OUTPUT_TOKENS: u64 = 2;

#[test]
fn failed_saves_are_reported_to_the_ai_log() {
    let logs = TempDir::new().unwrap();
    set_log_dir(logs.path());
    let root = TempDir::new().unwrap();
    let blocker = root.path().join("blocker");
    fs::write(&blocker, "not a directory").unwrap();

    AuditLog::at(blocker.join("audit.jsonl")).record(AuditEntry {
        tool: "file.write",
        risk: Risk::Write,
        approved: true,
        ok: true,
        elapsed: Duration::ZERO,
    });
    SkillLibrary::new(root.path().join("skills"), blocker.join("ledger.json")).record_use("demo");
    TokenStats::at(blocker.join("usage.json")).record("Qwen", INPUT_TOKENS, OUTPUT_TOKENS, 0);
    save_library_at(&blocker.join("library.json"), &HarnessLibrary::default());

    let memory = MemoryStore::at(blocker.clone());
    let remember = reply_with_call("remember", json!({"text": "kopi"}));
    let done = reply_with_call("done", json!({"summary": "ok"}));
    run_configured(vec![remember, done], TICKS, |rt| {
        rt.with_memory(memory)
            .with_run_store(RunStore::at(blocker.clone()))
    });

    let log = fs::read_to_string(ai_log_path().unwrap()).unwrap();
    for stage in [
        AUDIT_LOG_STAGE,
        LEDGER_SAVE_STAGE,
        STATS_SAVE_STAGE,
        LIBRARY_SAVE_STAGE,
        MEMORY_SAVE_STAGE,
        EPISODE_SAVE_STAGE,
        RUN_SAVE_STAGE,
    ] {
        assert!(log.contains(stage), "missing stage {stage} in:\n{log}");
    }
}
