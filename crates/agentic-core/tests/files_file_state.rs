use std::fs;
use std::path::PathBuf;
use std::thread::sleep;
use std::time::Duration;

use agentic_core::files::{FileStateGuard, FileTools, STALE_FILE_STATE_ERROR};
use agentic_core::settings::AppPaths;
use tempfile::TempDir;

const SETTLE: Duration = Duration::from_millis(20);

fn sandbox() -> (TempDir, FileTools) {
    let dir = TempDir::new().unwrap();
    let home = dir.path().join("home");
    fs::create_dir_all(&home).unwrap();
    let tools = FileTools::new(&AppPaths::at(&dir.path().join("app")), &home);
    (dir, tools)
}

fn workspace_file(tools: &FileTools, name: &str) -> PathBuf {
    let path = tools.resolve_workspace(name).unwrap();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).unwrap();
    }
    path
}

#[test]
fn same_agent_read_write_write_is_allowed() {
    let (_dir, tools) = sandbox();
    let path = workspace_file(&tools, "note.txt");
    fs::write(&path, "one").unwrap();
    tools
        .read_file_as("agent-a", "note.txt", None, None)
        .unwrap();
    sleep(SETTLE);
    tools.write_file_as("agent-a", "note.txt", "two").unwrap();
    sleep(SETTLE);
    tools.write_file_as("agent-a", "note.txt", "three").unwrap();
    assert_eq!(fs::read_to_string(&path).unwrap(), "three");
}

#[test]
fn other_agent_write_blocks_until_reread() {
    let (_dir, tools) = sandbox();
    let path = workspace_file(&tools, "note.txt");
    fs::write(&path, "awal").unwrap();
    tools
        .read_file_as("agent-a", "note.txt", None, None)
        .unwrap();
    sleep(SETTLE);
    tools
        .write_file_as("agent-b", "note.txt", "dari-b")
        .unwrap();
    let blocked = tools
        .write_file_as("agent-a", "note.txt", "dari-a")
        .unwrap_err();
    assert_eq!(blocked, STALE_FILE_STATE_ERROR);
    assert_eq!(fs::read_to_string(&path).unwrap(), "dari-b");
    tools
        .read_file_as("agent-a", "note.txt", None, None)
        .unwrap();
    tools
        .write_file_as("agent-a", "note.txt", "dari-a")
        .unwrap();
    assert_eq!(fs::read_to_string(&path).unwrap(), "dari-a");
}

#[test]
fn other_agent_write_blocks_patch_until_reread() {
    let (_dir, tools) = sandbox();
    let path = workspace_file(&tools, "doc.txt");
    fs::write(&path, "alpha beta").unwrap();
    tools
        .read_file_as("agent-a", "doc.txt", None, None)
        .unwrap();
    sleep(SETTLE);
    tools
        .write_file_as("agent-b", "doc.txt", "alpha gamma")
        .unwrap();
    let blocked = tools
        .patch_file_as("agent-a", "doc.txt", "alpha", "omega")
        .unwrap_err();
    assert_eq!(blocked, STALE_FILE_STATE_ERROR);
    assert_eq!(fs::read_to_string(&path).unwrap(), "alpha gamma");
    tools
        .read_file_as("agent-a", "doc.txt", None, None)
        .unwrap();
    tools
        .patch_file_as("agent-a", "doc.txt", "alpha", "omega")
        .unwrap();
    assert_eq!(fs::read_to_string(&path).unwrap(), "omega gamma");
}

#[test]
fn untracked_and_missing_files_are_allowed() {
    let (_dir, tools) = sandbox();
    let guard = &tools.file_state;
    let untracked = workspace_file(&tools, "untracked.txt");
    fs::write(&untracked, "x").unwrap();
    assert!(guard.check_write("agent-a", &untracked).is_ok());
    let missing = tools.resolve_workspace("missing.txt").unwrap();
    assert!(guard.check_write("agent-a", &missing).is_ok());
    tools
        .write_file_as("agent-a", "missing.txt", "baru")
        .unwrap();
    assert_eq!(fs::read_to_string(&missing).unwrap(), "baru");
}

#[test]
fn guard_clones_share_identity_and_state() {
    let (_dir, tools) = sandbox();
    let guard = &tools.file_state;
    assert_eq!(guard, &guard.clone());
    assert_ne!(guard, &FileStateGuard::default());
    let path = workspace_file(&tools, "shared.txt");
    fs::write(&path, "awal").unwrap();
    tools
        .read_file_as("agent-a", "shared.txt", None, None)
        .unwrap();
    sleep(SETTLE);
    let worker_tools = tools.clone();
    worker_tools
        .write_file_as("agent-b", "shared.txt", "dari-b")
        .unwrap();
    let blocked = tools
        .write_file_as("agent-a", "shared.txt", "dari-a")
        .unwrap_err();
    assert_eq!(blocked, STALE_FILE_STATE_ERROR);
}

#[test]
fn different_paths_are_independent() {
    let (_dir, tools) = sandbox();
    let first = workspace_file(&tools, "first.txt");
    fs::write(&first, "satu").unwrap();
    tools
        .read_file_as("agent-a", "first.txt", None, None)
        .unwrap();
    sleep(SETTLE);
    tools.write_file_as("agent-b", "second.txt", "dua").unwrap();
    tools
        .write_file_as("agent-a", "first.txt", "satu-baru")
        .unwrap();
    assert_eq!(fs::read_to_string(&first).unwrap(), "satu-baru");
    let second = tools.resolve_workspace("second.txt").unwrap();
    let blocked = tools
        .file_state
        .check_write("agent-a", &second)
        .unwrap_err();
    assert_eq!(blocked, STALE_FILE_STATE_ERROR);
}

#[test]
fn preview_read_records_agent_stamp() {
    let (_dir, tools) = sandbox();
    let dir = tools.session_dir("s1").unwrap();
    let path = dir.join("data.txt");
    fs::write(&path, "baris").unwrap();
    tools
        .read_file_preview_as("agent-a", "s1", "data.txt", 5)
        .unwrap();
    sleep(SETTLE);
    fs::write(&path, "baris dua").unwrap();
    tools.file_state.record_write("agent-b", &path);
    let blocked = tools.file_state.check_write("agent-a", &path).unwrap_err();
    assert_eq!(blocked, STALE_FILE_STATE_ERROR);
}
