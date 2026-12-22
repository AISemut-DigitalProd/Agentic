mod shadow_support;

use std::fs;
use std::path::PathBuf;
use std::process::Command;

use agentic_core::checkpoint::{CliGit, GitPort, RollbackService};
use agentic_core::replay::{FileSnapshot, StepInput};
use serde_json::json;
use shadow_support::{FakeGit, Fixture, NoThumbnails, RUN, fixture};

const INDEX_FILE: &str = "index.json";
const CORRUPT_INDEX: &str = "{ not json";
const BINARY_BYTES: [u8; 6] = [0, 159, 146, 150, 255, 0];

fn git_available() -> bool {
    Command::new("git").arg("--version").output().is_ok()
}

fn checkpoint(fx: &Fixture, step: u32, paths: &[PathBuf]) {
    fx.shadow.checkpoint_before_step(RUN, step, paths).unwrap();
}

fn assert_history_truncated(git: Box<dyn GitPort>) {
    let fx = fixture(git);
    let note = fx.work.join("note.txt");
    for step in 1..=3 {
        fs::write(&note, format!("v{step}")).unwrap();
        checkpoint(&fx, step, std::slice::from_ref(&note));
    }
    fs::write(&note, "final").unwrap();
    fx.shadow.rollback_to_step(RUN, 2).unwrap();
    assert_eq!(fs::read_to_string(&note).unwrap(), "v2");
    assert!(fx.shadow.commit_for_step(RUN, 1).is_some());
    assert!(fx.shadow.commit_for_step(RUN, 2).is_none());
    assert!(fx.shadow.commit_for_step(RUN, 3).is_none());
    assert_eq!(fx.shadow.next_checkpoint_step(RUN), 2);
    fx.shadow.rollback_to_step(RUN, 1).unwrap();
    assert_eq!(fs::read_to_string(&note).unwrap(), "v1");
    assert!(fx.shadow.checkpointed_steps(RUN).is_empty());
}

#[test]
fn rollback_truncates_history_after_target() {
    assert_history_truncated(Box::new(FakeGit::default()));
}

#[test]
fn rollback_truncates_history_with_real_git() {
    if git_available() {
        assert_history_truncated(Box::new(CliGit));
    }
}

#[test]
fn corrupt_index_falls_back_to_replay_snapshots() {
    let fx = fixture(Box::new(FakeGit::default()));
    let service = RollbackService {
        replay: &fx.replay,
        shadow: &fx.shadow,
    };
    let target = fx.work.join("a.txt");
    fs::write(&target, "before").unwrap();
    checkpoint(&fx, 1, std::slice::from_ref(&target));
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
    fs::write(fx.shadow_root.join(RUN).join(INDEX_FILE), CORRUPT_INDEX).unwrap();
    assert!(fx.shadow.rollback_to_step(RUN, 1).is_err());
    let report = service.rollback(RUN, 1);
    assert_eq!(report.restored.len(), 1);
    assert_eq!(fs::read_to_string(&target).unwrap(), "before");
}

fn assert_deleted_and_created_files(git: Box<dyn GitPort>) {
    let fx = fixture(git);
    let kept = fx.work.join("sub").join("kept.txt");
    let created = fx.work.join("made").join("deep").join("new.txt");
    fs::create_dir_all(kept.parent().unwrap()).unwrap();
    fs::write(&kept, "original").unwrap();
    checkpoint(&fx, 1, &[kept.clone(), created.clone()]);
    fs::remove_file(&kept).unwrap();
    fs::create_dir_all(created.parent().unwrap()).unwrap();
    fs::write(&created, "new").unwrap();
    let report = fx.shadow.rollback_to_step(RUN, 1).unwrap();
    assert_eq!(report.restored.len(), 1);
    assert_eq!(report.removed.len(), 1);
    assert_eq!(fs::read_to_string(&kept).unwrap(), "original");
    assert!(!created.exists());
    assert!(!fx.work.join("made").exists());
}

#[test]
fn rollback_restores_deleted_and_removes_created_files() {
    assert_deleted_and_created_files(Box::new(FakeGit::default()));
}

#[test]
fn rollback_restores_deleted_and_removes_created_files_with_real_git() {
    if git_available() {
        assert_deleted_and_created_files(Box::new(CliGit));
    }
}

#[test]
fn rollback_restores_binary_files_with_real_git() {
    if !git_available() {
        return;
    }
    let fx = fixture(Box::new(CliGit));
    let blob = fx.work.join("blob.bin");
    fs::write(&blob, BINARY_BYTES).unwrap();
    checkpoint(&fx, 1, std::slice::from_ref(&blob));
    fs::write(&blob, b"text").unwrap();
    fx.shadow.rollback_to_step(RUN, 1).unwrap();
    assert_eq!(fs::read(&blob).unwrap(), BINARY_BYTES);
}

#[cfg(unix)]
#[test]
fn rollback_removes_created_symlink_without_touching_target() {
    let fx = fixture(Box::new(FakeGit::default()));
    let target = fx.work.join("real.txt");
    let link = fx.work.join("link.txt");
    fs::write(&target, "keep").unwrap();
    checkpoint(&fx, 1, std::slice::from_ref(&link));
    std::os::unix::fs::symlink(&target, &link).unwrap();
    let report = fx.shadow.rollback_to_step(RUN, 1).unwrap();
    assert_eq!(report.removed.len(), 1);
    assert!(fs::symlink_metadata(&link).is_err());
    assert_eq!(fs::read_to_string(&target).unwrap(), "keep");
}
