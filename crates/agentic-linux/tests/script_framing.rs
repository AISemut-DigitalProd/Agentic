use std::io::{BufRead, BufReader, Read, Write};
use std::process::{Command, Stdio};

use agentic_linux::script::{python_program, shell_program};
use serde_json::{Value, json};

const REPLY_VALUE: &str = "page body";
const SCRIPT_NOTE: &str = "script saw";

fn spawn_python(source: &str) -> Option<std::process::Child> {
    Command::new("python3")
        .args(["-I", "-B", "-u", "-c", &python_program(source)])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .ok()
}

#[test]
fn python_prelude_frames_requests_and_replies() {
    let source =
        format!("page = tool('web_extract', url='http://x')\nprint('{SCRIPT_NOTE}', page)");
    let Some(mut child) = spawn_python(&source) else {
        return;
    };
    let mut stdout = BufReader::new(child.stdout.take().unwrap());
    let mut request_line = String::new();
    stdout.read_line(&mut request_line).unwrap();
    let request: Value = serde_json::from_str(request_line.trim()).unwrap();
    assert_eq!(request["id"], 1);
    assert_eq!(request["tool"], "web_extract");
    assert_eq!(request["args"], json!({"url": "http://x"}));

    let mut stdin = child.stdin.take().unwrap();
    writeln!(stdin, "{}", json!({"id": 1, "ok": REPLY_VALUE})).unwrap();
    drop(stdin);

    let mut stderr = String::new();
    child
        .stderr
        .take()
        .unwrap()
        .read_to_string(&mut stderr)
        .unwrap();
    child.wait().unwrap();
    assert!(stderr.contains(&format!("{SCRIPT_NOTE} {REPLY_VALUE}")));
}

#[test]
fn python_prelude_raises_on_error_reply() {
    let Some(mut child) = spawn_python("tool('read_file', path='a')") else {
        return;
    };
    let mut stdout = BufReader::new(child.stdout.take().unwrap());
    let mut request_line = String::new();
    stdout.read_line(&mut request_line).unwrap();
    let mut stdin = child.stdin.take().unwrap();
    writeln!(stdin, "{}", json!({"id": 1, "error": "denied"})).unwrap();
    drop(stdin);
    let mut stderr = String::new();
    child
        .stderr
        .take()
        .unwrap()
        .read_to_string(&mut stderr)
        .unwrap();
    let status = child.wait().unwrap();
    assert!(!status.success());
    assert!(stderr.contains("denied"));
}

#[test]
fn shell_prelude_sends_requests_on_descriptor_three() {
    let source = "echo '{\"id\":1,\"tool\":\"list_dir\",\"args\":{}}' >&3\necho plain";
    let mut child = Command::new("sh")
        .args(["-c", &shell_program(source)])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let mut stdout = String::new();
    child
        .stdout
        .take()
        .unwrap()
        .read_to_string(&mut stdout)
        .unwrap();
    let mut stderr = String::new();
    child
        .stderr
        .take()
        .unwrap()
        .read_to_string(&mut stderr)
        .unwrap();
    child.wait().unwrap();
    assert!(stdout.contains("list_dir"));
    assert!(!stdout.contains("plain"));
    assert!(stderr.contains("plain"));
}
