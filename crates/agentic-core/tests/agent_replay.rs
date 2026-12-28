#[path = "support/file_support.rs"]
mod file_support;
#[path = "support/recording_ui.rs"]
mod recording_ui;
#[path = "support/replay_harness.rs"]
mod replay_harness;
#[path = "support/replies.rs"]
mod replies;
#[path = "shadow_support/mod.rs"]
mod shadow_support;
#[path = "support/stub_ports.rs"]
mod stub_ports;

use std::fs;
use std::sync::mpsc::channel;
use std::time::Instant;

use agentic_core::agent::AgentRuntime;
use agentic_core::checkpoint::RunStore;
use agentic_core::replay::{resume_from_step, undo_files_from};
use recording_ui::RecordingUi;
use replay_harness::{
    FAKE_PNG, INSTRUCTION, ORIGINAL, PAGE_URL, REWRITTEN, RUN_ID, ViewExecutor, click_call,
    done_call, run, shadow_for, write_call,
};
use stub_ports::QueueLlm;

#[test]
fn every_executed_step_is_recorded_with_action_url_and_thumbnail() {
    let setup = run(
        vec![click_call("Next"), click_call("Back"), done_call()],
        Some(FAKE_PNG),
        false,
    );
    let steps = setup.store.steps(RUN_ID);
    assert_eq!(steps.len(), 3);
    assert_eq!(steps[0].index, 1);
    assert_eq!(steps[0].url, PAGE_URL);
    assert!(steps[0].observation.starts_with("page"));
    assert!(steps[0].screenshot_jpeg_base64.is_some());
    assert_eq!(steps[2].action["action"], "done");
}

#[test]
fn missing_screenshot_stores_no_thumbnail_without_failing() {
    let setup = run(vec![click_call("Next"), done_call()], None, false);
    let steps = setup.store.steps(RUN_ID);
    assert_eq!(steps.len(), 2);
    assert!(
        steps
            .iter()
            .all(|step| step.screenshot_jpeg_base64.is_none())
    );
}

#[test]
fn file_writes_are_snapshotted_and_undo_restores_them() {
    let setup = run(
        vec![
            write_call("a.txt", REWRITTEN),
            write_call("b.txt", REWRITTEN),
            done_call(),
        ],
        None,
        false,
    );
    let workspace = &setup.sandbox.tools.workspace;
    assert_eq!(
        fs::read_to_string(workspace.join("a.txt")).unwrap(),
        REWRITTEN
    );
    let steps = setup.store.steps(RUN_ID);
    assert_eq!(steps[0].files.len(), 1);
    assert_eq!(steps[1].files[0].before, None);
    let report = undo_files_from(&setup.store, RUN_ID, 1);
    assert_eq!(report.restored.len(), 1);
    assert_eq!(report.removed.len(), 1);
    assert_eq!(
        fs::read_to_string(workspace.join("a.txt")).unwrap(),
        ORIGINAL
    );
    assert!(!workspace.join("b.txt").exists());
}

#[test]
fn undo_from_a_later_step_keeps_earlier_changes() {
    let setup = run(
        vec![
            write_call("a.txt", REWRITTEN),
            write_call("b.txt", REWRITTEN),
            done_call(),
        ],
        None,
        false,
    );
    let workspace = &setup.sandbox.tools.workspace;
    undo_files_from(&setup.store, RUN_ID, 2);
    assert_eq!(
        fs::read_to_string(workspace.join("a.txt")).unwrap(),
        REWRITTEN
    );
    assert!(!workspace.join("b.txt").exists());
}

#[test]
fn shadow_checkpoints_use_the_replay_step_numbers() {
    let setup = run(
        vec![
            click_call("Next"),
            write_call("a.txt", REWRITTEN),
            done_call(),
        ],
        None,
        true,
    );
    let steps: Vec<u32> = shadow_for(&setup.sandbox)
        .checkpointed_steps(RUN_ID)
        .iter()
        .map(|entry| entry.step)
        .collect();
    assert_eq!(steps, vec![2]);
    assert_eq!(setup.store.steps(RUN_ID)[1].index, 2);
}

#[test]
fn irreversible_steps_are_flagged_in_the_timeline() {
    let setup = run(vec![click_call("Send"), done_call()], None, false);
    let timeline = setup.store.timeline(RUN_ID);
    assert!(timeline[0].irreversible.is_some());
    assert!(timeline[1].irreversible.is_none());
}

#[test]
fn resuming_from_a_recorded_step_restarts_a_runtime_with_that_history() {
    let setup = run(
        vec![click_call("Next"), click_call("Back"), done_call()],
        None,
        false,
    );
    let plan = resume_from_step(&setup.store, RUN_ID, 2, INSTRUCTION, 1).unwrap();
    assert_eq!(plan.url.as_deref(), Some(PAGE_URL));
    let runs = RunStore::at(setup.sandbox.dir.path().join("runs"));
    let path = runs.new_run_file();
    runs.save(&path, &plan.checkpoint).unwrap();
    let (_sender, receiver) = channel();
    let mut rt = AgentRuntime::new(
        ViewExecutor,
        QueueLlm::default(),
        RecordingUi::default(),
        receiver,
    )
    .with_run_store(runs);
    assert!(rt.resume_run_file(&path, Instant::now()));
    assert!(rt.state.running);
    assert_eq!(rt.state.task, INSTRUCTION);
    assert_eq!(rt.state.step, 2);
    let first = rt.state.messages[0]["content"].as_str().unwrap();
    assert!(first.contains("1. click"));
    assert!(first.contains(INSTRUCTION));
}
