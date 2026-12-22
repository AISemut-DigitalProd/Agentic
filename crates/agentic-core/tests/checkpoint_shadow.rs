use std::cell::RefCell;
use std::collections::HashMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::Command;

use agentic_core::checkpoint::{CliGit, GitPort, RollbackService, ShadowCheckpoints};
use agentic_core::replay::{FileSnapshot, ReplayStore, StepInput, Thumbnailer};
use serde_json::json;
use tempfile::tempdir;

const RUN: &str = "run-1";

struct NoThumbnails;

impl Thumbnailer for NoThumbnails {
    fn jpeg_thumbnail(&self, _png: &[u8], _max_width: u32) -> Option<Vec<u8>> {
        None
    }
}

#[derive(Default)]
struct FakeGit {
    commits: RefCell<HashMap<String, HashMap<PathBuf, Vec<u8>>>>,
}

impl GitPort for FakeGit {
    fn init(&self, git_dir: &Path, _work_tree: &Path) -> io::Result<()> {
        fs::create_dir_all(git_dir)
    }

    fn commit_paths(
        &self,
        _git_dir: &Path,
        work_tree: &Path,
        relative_paths: &[PathBuf],
        _message: &str,
    ) -> io::Result<String> {
        let mut files = HashMap::new();
        for path in relative_paths {
            files.insert(path.clone(), fs::read(work_tree.join(path))?);
        }
        let mut commits = self.commits.borrow_mut();
        let id = format!("commit-{}", commits.len() + 1);
        commits.insert(id.clone(), files);
        Ok(id)
    }

    fn restore_paths(
        &self,
        _git_dir: &Path,
        work_tree: &Path,
        commit: &str,
        relative_paths: &[PathBuf],
    ) -> io::Result<()> {
        let commits = self.commits.borrow();
        let files = commits
            .get(commit)
            .ok_or_else(|| io::Error::other("no commit"))?;
        for path in relative_paths {
            let content = files.get(path).ok_or_else(|| io::Error::other("no path"))?;
            fs::write(work_tree.join(path), content)?;
        }
        Ok(())
    }
}

fn record_step(store: &ReplayStore, action: &str) {
    let input = StepInput {
        action: json!({ "action": action }),
        ..StepInput::default()
    };
    store.record(RUN, input, &NoThumbnails).unwrap();
}

struct Fixture {
    _dir: tempfile::TempDir,
    work: PathBuf,
    replay: ReplayStore,
    shadow: ShadowCheckpoints,
}

fn fixture(git: Box<dyn GitPort>) -> Fixture {
    let dir = tempdir().unwrap();
    let work = dir.path().join("project");
    fs::create_dir_all(&work).unwrap();
    let replay = ReplayStore::at(dir.path().join("replay"));
    let shadow = ShadowCheckpoints::new(dir.path().join("shadow"), work.clone(), git);
    Fixture {
        _dir: dir,
        work,
        replay,
        shadow,
    }
}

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
