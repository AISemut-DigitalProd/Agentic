use std::fs;
use std::os::unix::fs::PermissionsExt;

use agentic_core::cli_agents::detect_binary;
use tempfile::TempDir;

const EXECUTABLE: u32 = 0o755;
const PLAIN: u32 = 0o644;

fn write_script(dir: &TempDir, name: &str, mode: u32) -> String {
    let path = dir.path().join(name);
    fs::write(&path, "#!/bin/sh\nexit 0\n").unwrap();
    fs::set_permissions(&path, fs::Permissions::from_mode(mode)).unwrap();
    path.to_string_lossy().into_owned()
}

#[test]
fn custom_executable_path_is_detected() {
    let dir = TempDir::new().unwrap();
    let path = write_script(&dir, "fake-agent", EXECUTABLE);
    assert_eq!(
        detect_binary("codex", &path).unwrap().to_string_lossy(),
        path
    );
}

#[test]
fn non_executable_custom_path_is_rejected() {
    let dir = TempDir::new().unwrap();
    let path = write_script(&dir, "plain-file", PLAIN);
    assert!(detect_binary("codex", &path).is_none());
}

#[test]
fn missing_custom_command_is_not_found() {
    assert!(detect_binary("codex", "/nonexistent/agentic-fake-bin").is_none());
}

#[test]
fn unknown_agent_without_custom_command_is_not_found() {
    assert!(detect_binary("unknown-agent", "").is_none());
}
