use std::fs;
use std::path::Path;
use std::process::Command;

use agentic_core::delegate::{BRANCH_PREFIX, WORKTREE_DIR, Worktree};
use tempfile::TempDir;

fn run(dir: &Path, args: &[&str]) {
    let status = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(args)
        .status()
        .unwrap();
    assert!(status.success(), "git {args:?} failed");
}

fn repo() -> TempDir {
    let dir = TempDir::new().unwrap();
    run(dir.path(), &["init", "-q"]);
    run(dir.path(), &["config", "user.email", "t@example.test"]);
    run(dir.path(), &["config", "user.name", "tester"]);
    fs::write(dir.path().join("a.txt"), "one").unwrap();
    run(dir.path(), &["add", "."]);
    run(dir.path(), &["commit", "-q", "-m", "init"]);
    dir
}

#[test]
fn outside_git_there_is_no_worktree() {
    let dir = TempDir::new().unwrap();
    assert!(Worktree::create(dir.path(), "x").is_none());
}

#[test]
fn creates_isolated_worktree_on_its_own_branch() {
    let dir = repo();
    let tree = Worktree::create(dir.path(), "job 1/../x").unwrap();
    assert!(tree.path.join("a.txt").exists());
    assert!(tree.path.starts_with(tree.repo.join(WORKTREE_DIR)));
    assert!(tree.branch.starts_with(BRANCH_PREFIX));
    assert!(!tree.branch.contains(' ') && !tree.path.to_string_lossy().contains(".."));
    assert!(tree.context_note().contains(&tree.branch));
}

#[test]
fn untouched_worktree_is_pruned_with_its_branch() {
    let dir = repo();
    let tree = Worktree::create(dir.path(), "clean").unwrap();
    let report = tree.finalize();
    assert!(report.pruned);
    assert!(!tree.path.exists());
    let branches = Command::new("git")
        .arg("-C")
        .arg(dir.path())
        .args(["branch", "--list"])
        .output()
        .unwrap();
    assert!(!String::from_utf8_lossy(&branches.stdout).contains(BRANCH_PREFIX));
}

#[test]
fn dirty_worktree_is_kept() {
    let dir = repo();
    let tree = Worktree::create(dir.path(), "dirty").unwrap();
    fs::write(tree.path.join("new.txt"), "work").unwrap();
    let report = tree.finalize();
    assert!(report.dirty && !report.pruned);
    assert!(tree.path.join("new.txt").exists());
    assert_eq!(report.to_json()["pruned"], false);
}

#[test]
fn committed_worktree_is_kept() {
    let dir = repo();
    let tree = Worktree::create(dir.path(), "committed").unwrap();
    fs::write(tree.path.join("new.txt"), "work").unwrap();
    run(&tree.path, &["add", "."]);
    run(
        &tree.path,
        &[
            "-c",
            "user.email=t@example.test",
            "-c",
            "user.name=t",
            "commit",
            "-q",
            "-m",
            "work",
        ],
    );
    let report = tree.finalize();
    assert_eq!(report.commits, 1);
    assert!(!report.dirty && !report.pruned);
}

#[test]
fn missing_path_counts_as_pruned() {
    let dir = repo();
    let tree = Worktree::create(dir.path(), "gone").unwrap();
    fs::remove_dir_all(&tree.path).unwrap();
    assert!(tree.finalize().pruned);
}

#[test]
fn failed_inspection_keeps_the_worktree() {
    let dir = repo();
    let mut tree = Worktree::create(dir.path(), "odd").unwrap();
    tree.base_commit = "0000000000000000000000000000000000000000".to_string();
    let report = tree.finalize();
    assert!(report.inspection_failed && !report.pruned);
    assert!(report.note.is_some());
    assert!(tree.path.exists());
}
