#![cfg(target_os = "linux")]

use std::fs;
use std::time::{Duration, Instant};

use agentic_linux::sandbox::{SandboxMode, SandboxOutput, SandboxSpec, run_sandboxed};
use tempfile::TempDir;

const PYTHON: &str = "/usr/bin/python3";

fn python(dir: &TempDir, code: &str, timeout_secs: u64) -> SandboxOutput {
    let argv = vec![PYTHON.to_string(), "-u".into(), "-c".into(), code.into()];
    let spec = SandboxSpec::new(argv, dir.path().to_path_buf(), timeout_secs);
    run_sandboxed(SandboxMode::Bwrap, &spec)
}

#[test]
fn network_is_closed_inside_the_sandbox() {
    let dir = TempDir::new().unwrap();
    let code = "import socket\ntry:\n    socket.create_connection(('1.1.1.1', 80), timeout=2)\n    print('open')\nexcept OSError as error:\n    print('closed', error.errno)";
    let output = python(&dir, code, 10);
    assert!(output.success(), "{output:?}");
    assert_eq!(output.stdout.trim(), "closed 101");
}

#[test]
fn timeout_kills_a_runaway_program() {
    let dir = TempDir::new().unwrap();
    let started = Instant::now();
    let output = python(&dir, "import time\nprint('start')\ntime.sleep(30)", 1);
    assert!(started.elapsed() < Duration::from_secs(8));
    assert!(output.timed_out);
    assert!(!output.success());
    assert_eq!(output.stdout.trim(), "start");
    assert!(
        output
            .stderr
            .starts_with("Execution timed out after 1 seconds.")
    );
}

#[test]
fn workspace_is_writable_and_home_is_hidden() {
    let dir = TempDir::new().unwrap();
    let home = std::env::var("HOME").unwrap();
    let code = format!(
        "import os\nopen('out.txt', 'w').write('hasil')\nprint(os.getcwd(), os.path.exists({home:?}))"
    );
    let output = python(&dir, &code, 10);
    assert!(output.success(), "{output:?}");
    assert_eq!(output.stdout.trim(), "/workspace False");
    assert_eq!(
        fs::read_to_string(dir.path().join("out.txt")).unwrap(),
        "hasil"
    );
}

#[test]
fn memory_above_the_limit_is_refused() {
    let dir = TempDir::new().unwrap();
    let code = "x = bytearray(800 * 1024 * 1024)\nprint('allocated')";
    let output = python(&dir, code, 20);
    assert!(!output.success(), "{output:?}");
    assert!(!output.stdout.contains("allocated"));
}

#[test]
fn stdin_and_exit_codes_pass_through() {
    let dir = TempDir::new().unwrap();
    let argv = vec![
        PYTHON.to_string(),
        "-c".into(),
        "import sys\nprint(sys.stdin.read().upper())\nsys.exit(3)".into(),
    ];
    let spec = SandboxSpec::new(argv, dir.path().to_path_buf(), 10).with_stdin("halo");
    let output = run_sandboxed(SandboxMode::Bwrap, &spec);
    assert_eq!(output.exit_code, Some(3));
    assert_eq!(output.stdout.trim(), "HALO");
}
