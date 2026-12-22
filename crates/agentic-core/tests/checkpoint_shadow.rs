mod shadow_support;

use std::fs;
use std::path::PathBuf;
use std::process::Command;

use agentic_core::checkpoint::{CliGit, RollbackService};
use agentic_core::replay::{FileSnapshot, StepInput};
use serde_json::json;
use shadow_support::{FakeGit, Fixture, NoThumbnails, RUN, fixture, record_step};

fn run_scenario(fx: &Fixture) {
    let service = RollbackService {
        replay: &fx.replay,
        shadow: &fx.shadow,
    };
    let note = fx.work.join("note.txt");
    let fresh = fx.work.join("fresh.txt");
    fs::write(&note, "v1").unwrap();
    assert_eq!(
        service
            .checkpoint_next_step(RUN, std::slice::from_ref(&note))
            .unwrap(),
        1
    );
    fs::write(&note, "v2").unwrap();
    record_step(&fx.replay, "write_file");
    service
        .checkpoint_next_step(RUN, &[note.clone(), fresh.clone()])
        .unwrap();
    fs::write(&note, "v3").unwrap();
    fs::write(&fresh, "new").unwrap();
    record_step(&fx.replay, "write_file");

    let views = service.steps(RUN);
    assert_eq!(views.len(), 2);
    assert!(views.iter().all(|view| view.commit.is_some()));

    let report = service.rollback(RUN, 2);
    assert_eq!(report.restored.len(), 1);
    assert_eq!(report.removed.len(), 1);
    assert_eq!(fs::read_to_string(&note).unwrap(), "v2");
    assert!(!fresh.exists());

    service.rollback(RUN, 1);
    assert_eq!(fs::read_to_string(&note).unwrap(), "v1");
}

#[test]
fn rollback_restores_files_as_before_step() {
    run_scenario(&fixture(Box::new(FakeGit::default())));
}

#[test]
fn rollback_with_real_git_when_available() {
    if Command::new("git").arg("--version").output().is_err() {
        return;
    }
    let fx = fixture(Box::new(CliGit));
    run_scenario(&fx);
    assert!(!fx.work.join(".git").exists());
}

#[test]
fn falls_back_to_replay_snapshots_without_checkpoints() {
    let fx = fixture(Box::new(FakeGit::default()));
    let service = RollbackService {
        replay: &fx.replay,
        shadow: &fx.shadow,
    };
    let target = fx.work.join("a.txt");
    fs::write(&target, "after").unwrap();
    let input = StepInput {
        action: json!({ "action": "write_file" }),
        files: vec![FileSnapshot {
            path: target.to_string_lossy().to_string(),
            before: Some("before".to_string()),
        }],
        ..StepInput::default()
    };
    fx.replay.record(RUN, input, &NoThumbnails).unwrap();
    let report = service.rollback(RUN, 1);
    assert_eq!(report.restored.len(), 1);
    assert_eq!(fs::read_to_string(&target).unwrap(), "before");
}

#[test]
fn rollback_reports_irreversible_steps_and_rejects_bad_input() {
    let fx = fixture(Box::new(FakeGit::default()));
    let service = RollbackService {
        replay: &fx.replay,
        shadow: &fx.shadow,
    };
    let file = fx.work.join("x.txt");
    fs::write(&file, "1").unwrap();
    service.checkpoint_next_step(RUN, &[file]).unwrap();
    let send = StepInput {
        action: json!({"action": "click", "label": "Send"}),
        url: "https://mail.test".to_string(),
        ..StepInput::default()
    };
    fx.replay.record(RUN, send, &NoThumbnails).unwrap();
    assert_eq!(service.rollback(RUN, 1).cannot_undo.len(), 1);
    let outside = PathBuf::from("/etc/passwd");
    assert!(
        fx.shadow
            .checkpoint_before_step(RUN, 5, &[outside])
            .is_err()
    );
    assert!(fx.shadow.checkpoint_before_step("../evil", 1, &[]).is_err());
}
