use std::ffi::OsString;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

use agentic_core::doctor::{BrowserProbe, CommandProbe, Doctor, FixKind, FixRunner, KeyTester};
use agentic_core::llm::{KeyState, KeyStatus};
use agentic_linux::doctor::{
    GuidanceFixRunner, PathCommandProbe, SnapshotKeyTester, StaticBrowserProbe,
};
use tempfile::TempDir;

const EXECUTABLE_MODE: u32 = 0o755;
const PLAIN_MODE: u32 = 0o644;

fn install(dir: &Path, name: &str, body: &str, mode: u32) {
    let path = dir.join(name);
    fs::write(&path, body).unwrap();
    fs::set_permissions(&path, fs::Permissions::from_mode(mode)).unwrap();
}

fn probe_for(dir: &Path) -> PathCommandProbe {
    PathCommandProbe::from_path_value(&OsString::from(dir))
}

fn status(reference: &str, state: KeyState) -> KeyStatus {
    KeyStatus {
        reference: reference.into(),
        masked: "****abcd".into(),
        state,
        retry_in: None,
        quota: None,
        uses: 0,
    }
}

#[test]
fn locates_only_executable_files_on_path() {
    let dir = TempDir::new().unwrap();
    install(dir.path(), "tool", "#!/bin/sh\n", EXECUTABLE_MODE);
    install(dir.path(), "plain", "data", PLAIN_MODE);
    let probe = probe_for(dir.path());
    assert!(probe.locate("tool").unwrap().ends_with("/tool"));
    assert!(probe.locate("plain").is_none());
    assert!(probe.locate("missing").is_none());
}

#[test]
fn version_reports_first_output_line() {
    let dir = TempDir::new().unwrap();
    install(
        dir.path(),
        "tool",
        "#!/bin/sh\necho 'tool 1.2.3'\necho second\n",
        EXECUTABLE_MODE,
    );
    install(dir.path(), "broken", "#!/bin/sh\nexit 3\n", EXECUTABLE_MODE);
    let probe = probe_for(dir.path());
    assert_eq!(probe.version("tool").as_deref(), Some("tool 1.2.3"));
    assert!(probe.version("broken").is_none());
    assert!(probe.version("missing").is_none());
}

#[test]
fn snapshot_key_tester_maps_state_without_network() {
    let tester = SnapshotKeyTester::new(vec![
        status("ok", KeyState::Ready),
        status("empty", KeyState::Exhausted),
        status("bad", KeyState::Rejected),
    ]);
    assert_eq!(tester.statuses().len(), 3);
    assert!(tester.test("ok").is_ok());
    assert!(tester.test("empty").is_err());
    assert!(tester.test("bad").is_err());
    assert!(tester.test("unknown").is_err());
}

#[test]
fn browser_probe_and_guidance_runner() {
    assert!(StaticBrowserProbe::new(true).is_connected());
    assert!(!StaticBrowserProbe::new(false).is_connected());
    let message = GuidanceFixRunner.run(FixKind::InstallTesseract).unwrap();
    assert!(message.contains("tesseract"));
}

#[test]
fn doctor_runs_with_real_adapters_over_empty_path() {
    let dir = TempDir::new().unwrap();
    let commands = probe_for(dir.path());
    let keys = SnapshotKeyTester::new(vec![status("ok", KeyState::Ready)]);
    let browser = StaticBrowserProbe::new(true);
    let report = Doctor {
        commands: &commands,
        keys: &keys,
        browser: &browser,
    }
    .run();
    assert!(!report.checks.is_empty());
}
