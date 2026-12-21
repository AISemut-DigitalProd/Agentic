#[path = "support/recording_ui.rs"]
mod recording_ui;
#[path = "support/replies.rs"]
mod replies;
#[path = "support/review_llm.rs"]
mod review_llm;
#[path = "support/skill_support.rs"]
mod skill_support;
#[path = "support/stub_ports.rs"]
mod stub_ports;
#[path = "support/stub_runtime.rs"]
mod stub_runtime;

use std::fs;

use agentic_core::agent::{
    REVIEW_FAILED_LOG, REVIEW_INSTRUCTION, REVIEW_INTERVAL_TURNS, REVIEW_INVALID_LOG,
    REVIEW_NOTHING_LOG, REVIEW_STARTED_LOG, fill_slot, parse_review, review_due,
};
use agentic_core::memory::{MemoryStore, MemoryTarget};
use replies::text_reply;
use review_llm::{started_runtime, tick_at_step};
use skill_support::{library, write_skill};
use stub_runtime::run_configured;
use tempfile::TempDir;

const FIRST_REVIEW_STEP: u32 = REVIEW_INTERVAL_TURNS;
const SECOND_REVIEW_STEP: u32 = 2 * REVIEW_INTERVAL_TURNS;
const DECISION: &str = r#"{"memory": [{"target": "user", "text": "Prefers short answers"}, {"target": "memory", "text": "Repo uses rustfmt 2024"}], "learn_skill": [{"name": "Release Notes", "description": "Write notes", "steps": ["Collect commits"], "tags": ["docs"]}], "evolve_skill": [{"name": "demo", "lesson": "Check the log first."}]}"#;

#[test]
fn review_is_due_every_interval_since_the_last_review() {
    assert!(!review_due(REVIEW_INTERVAL_TURNS - 1, 0, false));
    assert!(review_due(FIRST_REVIEW_STEP, 0, false));
    assert!(!review_due(FIRST_REVIEW_STEP, FIRST_REVIEW_STEP, false));
    assert!(!review_due(
        SECOND_REVIEW_STEP - 1,
        FIRST_REVIEW_STEP,
        false
    ));
    assert!(review_due(SECOND_REVIEW_STEP, FIRST_REVIEW_STEP, false));
    assert!(review_due(FIRST_REVIEW_STEP, SECOND_REVIEW_STEP + 1, false));
}

#[test]
fn review_is_not_due_while_one_is_pending() {
    assert!(!review_due(SECOND_REVIEW_STEP, 0, true));
}

#[test]
fn short_run_requests_no_review() {
    let (mut rt, _, llm) = started_runtime(|rt| rt);
    tick_at_step(&mut rt, REVIEW_INTERVAL_TURNS - 1);
    assert_eq!(llm.request_count(), 0);
    assert!(!rt.state.review.is_pending());
}

#[test]
fn tenth_turn_sends_shared_prefix_plus_instruction() {
    let (mut rt, ui, llm) = started_runtime(|rt| rt);
    tick_at_step(&mut rt, FIRST_REVIEW_STEP);
    assert_eq!(llm.request_count(), 1);
    let (messages, _) = llm.last_request();
    let (instruction, prefix) = messages.split_last().unwrap();
    assert_eq!(prefix, rt.state.messages.as_slice());
    assert_eq!(instruction["content"], REVIEW_INSTRUCTION);
    assert!(rt.state.review.is_pending());
    assert!(ui.lines().iter().any(|line| line == REVIEW_STARTED_LOG));
}

#[test]
fn pending_review_blocks_a_second_request() {
    let (mut rt, _, llm) = started_runtime(|rt| rt);
    tick_at_step(&mut rt, FIRST_REVIEW_STEP);
    tick_at_step(&mut rt, SECOND_REVIEW_STEP);
    assert_eq!(llm.request_count(), 1);
}

#[test]
fn filled_review_saves_memory_and_skills() {
    let memory_dir = TempDir::new().unwrap();
    let memory = MemoryStore::at(memory_dir.path().to_path_buf());
    let (_dir, lib) = library();
    write_skill(&lib, "demo", "# Demo\n");
    let (store, skills) = (memory.clone(), lib.clone());
    let (mut rt, _, llm) = started_runtime(|rt| rt.with_memory(store).with_skills(skills));
    tick_at_step(&mut rt, FIRST_REVIEW_STEP);
    fill_slot(&llm.last_request().1, Ok(text_reply(DECISION)));
    tick_at_step(&mut rt, FIRST_REVIEW_STEP);
    assert_eq!(
        memory.list(MemoryTarget::User),
        vec!["Prefers short answers"]
    );
    assert_eq!(
        memory.list(MemoryTarget::Memory),
        vec!["Repo uses rustfmt 2024"]
    );
    let learned = fs::read_to_string(lib.dir().join("release-notes.md")).unwrap();
    assert!(learned.contains("1. Collect commits"));
    let evolved = fs::read_to_string(lib.dir().join("demo.md")).unwrap();
    assert!(evolved.contains("- Check the log first."));
    assert!(!rt.state.review.is_pending());
}

#[test]
fn empty_decision_is_logged_and_saves_nothing() {
    let (mut rt, ui, llm) = started_runtime(|rt| rt);
    tick_at_step(&mut rt, FIRST_REVIEW_STEP);
    fill_slot(&llm.last_request().1, Ok(text_reply(r#"{"memory": []}"#)));
    tick_at_step(&mut rt, FIRST_REVIEW_STEP);
    assert!(ui.lines().iter().any(|line| line == REVIEW_NOTHING_LOG));
}

#[test]
fn malformed_replies_are_rejected() {
    assert!(parse_review("not json").is_none());
    assert!(parse_review(r#"{"memory": "oops"}"#).is_none());
    assert!(parse_review(r#"{"learn_skill": ["oops"]}"#).is_none());
    assert!(parse_review("[]").is_none());
}

#[test]
fn malformed_reply_writes_nothing_and_logs() {
    let memory_dir = TempDir::new().unwrap();
    let memory = MemoryStore::at(memory_dir.path().to_path_buf());
    let store = memory.clone();
    let (mut rt, ui, llm) = started_runtime(|rt| rt.with_memory(store));
    tick_at_step(&mut rt, FIRST_REVIEW_STEP);
    fill_slot(
        &llm.last_request().1,
        Ok(text_reply(r#"{"memory": "oops"}"#)),
    );
    tick_at_step(&mut rt, FIRST_REVIEW_STEP);
    assert!(memory.list(MemoryTarget::User).is_empty());
    assert!(memory.list(MemoryTarget::Memory).is_empty());
    assert!(ui.lines().iter().any(|line| line == REVIEW_INVALID_LOG));
    assert!(!rt.state.review.is_pending());
}

#[test]
fn failed_review_is_logged_only() {
    let (mut rt, ui, llm) = started_runtime(|rt| rt);
    tick_at_step(&mut rt, FIRST_REVIEW_STEP);
    fill_slot(&llm.last_request().1, Err("boom".into()));
    tick_at_step(&mut rt, FIRST_REVIEW_STEP);
    let failed = format!("{REVIEW_FAILED_LOG}: boom");
    assert!(ui.lines().iter().any(|line| line == &failed));
    assert!(rt.state.running);
}

#[test]
fn port_without_summarize_leaves_nothing_pending() {
    let (mut rt, _, _) = run_configured(Vec::new(), 1, |rt| rt);
    rt.state.step = FIRST_REVIEW_STEP;
    rt.tick(std::time::Instant::now());
    assert!(!rt.state.review.is_pending());
    assert!(rt.state.running);
}
