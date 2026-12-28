use std::fs;
use std::path::Path;
use std::process::Command;
use std::time::Duration;

use agentic_core::context_refs::{
    ContextPorts, DiffPort, GitDiffPort, UrlPort, WebUrlPort, expand_references, run_capped,
};
use tempfile::TempDir;

const AMPLE_CONTEXT: usize = 100_000;
const SHORT_TIMEOUT: Duration = Duration::from_millis(200);
const GENEROUS_TIMEOUT: Duration = Duration::from_secs(10);
const SMALL_CAP: usize = 64;

fn git(dir: &Path, args: &[&str]) {
    let status = Command::new("git")
        .args(args)
        .current_dir(dir)
        .status()
        .unwrap();
    assert!(status.success());
}

fn repository() -> TempDir {
    let dir = TempDir::new().unwrap();
    git(dir.path(), &["init", "-q"]);
    git(dir.path(), &["config", "user.email", "test@example.com"]);
    git(dir.path(), &["config", "user.name", "Test"]);
    fs::write(dir.path().join("a.txt"), "one\n").unwrap();
    git(dir.path(), &["add", "."]);
    git(dir.path(), &["commit", "-q", "-m", "init"]);
    dir
}

#[tokio::test]
async fn diff_port_reports_unstaged_and_staged_changes() {
    let repo = repository();
    fs::write(repo.path().join("a.txt"), "one\ntwo\n").unwrap();
    let port = GitDiffPort::new(repo.path().to_path_buf());
    assert!(port.diff(false).await.unwrap().contains("+two"));
    assert!(port.diff(true).await.unwrap().is_empty());
    git(repo.path(), &["add", "."]);
    assert!(port.diff(true).await.unwrap().contains("+two"));
}

#[tokio::test]
async fn diff_port_errors_outside_a_repository() {
    let dir = TempDir::new().unwrap();
    let port = GitDiffPort::new(dir.path().to_path_buf());
    assert!(port.diff(false).await.is_err());
}

#[test]
fn run_capped_truncates_oversized_output() {
    let output = run_capped("yes", &[], Path::new("."), GENEROUS_TIMEOUT, SMALL_CAP).unwrap();
    assert!(output.starts_with("y\ny\n"));
    assert!(output.ends_with("diff truncated"));
}

#[test]
fn run_capped_kills_a_command_that_runs_too_long() {
    let error = run_capped("sleep", &["5"], Path::new("."), SHORT_TIMEOUT, SMALL_CAP).unwrap_err();
    assert!(error.contains("timed out"));
}

#[tokio::test]
async fn url_port_refuses_non_public_hosts() {
    let result = WebUrlPort.fetch("http://127.0.0.1:9/").await;
    assert!(result.is_err());
}

#[tokio::test]
async fn adapters_plug_into_reference_expansion() {
    let repo = repository();
    fs::write(repo.path().join("a.txt"), "one\ntwo\n").unwrap();
    let diff = GitDiffPort::new(repo.path().to_path_buf());
    let ports = ContextPorts {
        diff: &diff,
        url: &WebUrlPort,
    };
    let expanded = expand_references(
        "review @diff and @file:a.txt",
        repo.path(),
        AMPLE_CONTEXT,
        &ports,
    )
    .await;
    assert_eq!(expanded.expanded, 2);
    assert!(expanded.attached_context().contains("+two"));
    assert!(expanded.attached_context().contains("```"));
    assert!(!expanded.attached_context().contains("review @diff"));
}

#[tokio::test]
async fn file_references_cannot_escape_the_workspace() {
    let dir = TempDir::new().unwrap();
    let diff = GitDiffPort::new(dir.path().to_path_buf());
    let ports = ContextPorts {
        diff: &diff,
        url: &WebUrlPort,
    };
    let expanded =
        expand_references("@file:../../etc/passwd", dir.path(), AMPLE_CONTEXT, &ports).await;
    assert_eq!(expanded.expanded, 0);
    assert_eq!(expanded.warnings.len(), 1);
}
