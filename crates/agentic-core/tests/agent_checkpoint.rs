#[path = "support/recording_ui.rs"]
mod recording_ui;
#[path = "support/scripted.rs"]
mod scripted;

use std::path::Path;
use std::time::Instant;

use agentic_core::agent::{NOTHING_TO_RESUME_LOG, RESUMING_LOG};
use agentic_core::checkpoint::{APPROVAL_EXPIRED, RunCheckpoint, RunStore};
use agentic_core::settings::AppPaths;
use scripted::{Scripted, call, drive, scripted, scroll};
use serde_json::json;
use tempfile::tempdir;

fn with_store(
    results: Vec<agentic_core::agent::ReplyResult>,
    root: &Path,
) -> (Scripted, recording_ui::RecordingUi) {
    let (rt, ui) = scripted(results);
    (
        rt.with_run_store(RunStore::at(AppPaths::at(root).runs_dir())),
        ui,
    )
}

fn saved(rt: &Scripted) -> RunCheckpoint {
    RunStore::load(rt.state.run_file.as_ref().unwrap()).unwrap()
}

#[test]
fn every_new_task_gets_its_own_run_file() {
    let dir = tempdir().unwrap();
    let (mut rt, _) = with_store(vec![scroll(1), scroll(2)], dir.path());
    let now = Instant::now();
    rt.chat("", "first", now);
    drive(&mut rt, now, 1);
    let first = rt.state.run_file.clone().unwrap();
    rt.stop();
    rt.chat("", "second", now);
    drive(&mut rt, now, 1);
    let second = rt.state.run_file.clone().unwrap();
    assert_ne!(first, second);
    assert_eq!(RunStore::load(&first).unwrap().task, "first");
    assert_eq!(saved(&rt).task, "second");
}

#[test]
fn finished_runs_are_marked_done_and_not_resumed() {
    let dir = tempdir().unwrap();
    let (mut rt, _) = with_store(vec![call("done", json!({"summary": "ok"}))], dir.path());
    let now = Instant::now();
    rt.start("", "finish quickly", now);
    drive(&mut rt, now, 3);
    assert!(saved(&rt).done);
    let (mut fresh, fresh_ui) = with_store(vec![], dir.path());
    assert!(!fresh.resume_latest_run(now));
    assert_eq!(fresh_ui.lines(), [NOTHING_TO_RESUME_LOG]);
}

#[test]
fn restart_resumes_the_pending_run_with_an_expired_approval() {
    let dir = tempdir().unwrap();
    let (mut rt, _) = with_store(vec![call("click", json!({"ref": "e1"}))], dir.path());
    let now = Instant::now();
    rt.start("", "click the button", now);
    drive(&mut rt, now, 3);
    assert!(rt.state.pending_approval.is_some());
    assert!(saved(&rt).pending.is_some());
    let (mut restarted, ui) = with_store(vec![], dir.path());
    restarted.toggle_pause(now);
    assert!(restarted.state.running);
    assert_eq!(restarted.state.task, "click the button");
    let last = restarted.state.messages.last().unwrap();
    assert_eq!(
        (last["role"].as_str(), last["content"].as_str()),
        (Some("tool"), Some(APPROVAL_EXPIRED))
    );
    assert!(ui.lines().iter().any(|line| line == RESUMING_LOG));
}

#[test]
fn stop_clears_transient_state_but_keeps_the_run_resumable() {
    let dir = tempdir().unwrap();
    let (mut rt, _) = with_store(vec![call("click", json!({"ref": "e1"}))], dir.path());
    let now = Instant::now();
    rt.start("", "stoppable", now);
    drive(&mut rt, now, 3);
    rt.state.grants.allow_all = true;
    let file = rt.state.run_file.clone().unwrap();
    rt.stop();
    assert!(rt.state.pending_approval.is_none() && !rt.state.grants.allow_all);
    assert!(!rt.state.running && !rt.state.paused && rt.state.messages.is_empty());
    assert!(!RunStore::load(&file).unwrap().done);
    let (mut fresh, _) = with_store(vec![], dir.path());
    assert!(fresh.resume_latest_run(now));
    assert_eq!(fresh.state.run_file, Some(file));
}

#[test]
fn nothing_to_resume_is_reported() {
    let dir = tempdir().unwrap();
    let (mut rt, ui) = with_store(vec![], dir.path());
    rt.toggle_pause(Instant::now());
    assert!(!rt.state.running);
    assert_eq!(ui.lines(), [NOTHING_TO_RESUME_LOG]);
}
