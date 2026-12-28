#[path = "support/file_support.rs"]
mod file_support;
#[path = "support/recording_ui.rs"]
mod recording_ui;
#[path = "support/replies.rs"]
mod replies;
#[path = "support/stub_ports.rs"]
mod stub_ports;
#[path = "support/stub_runtime.rs"]
mod stub_runtime;

use std::os::unix::fs::symlink;
use std::time::Instant;

use agentic_core::files::{HINT_FILENAME, MAX_HINT_CHARS};
use agentic_core::llm::ChatReply;
use agentic_core::safety::fence_untrusted_content;
use file_support::FileSandbox;
use replies::reply_with_call;
use serde_json::json;
use stub_ports::{Runtime, tool_contents};
use stub_runtime::run_configured;

const TICKS: usize = 16;
const HEADER_PREFIX: &str = "[Subdirectory context discovered: ";

fn read_call(path: &str) -> ChatReply {
    reply_with_call("read_file", json!({"path": path}))
}

fn run_reads(sandbox: &FileSandbox, paths: &[&str]) -> Runtime {
    let tools = sandbox.tools.clone();
    let replies = paths.iter().map(|path| read_call(path)).collect();
    let (rt, _, _) = run_configured(replies, TICKS, |rt| rt.with_files(tools));
    rt
}

fn hint_path(directory: &str) -> String {
    format!("{directory}/{HINT_FILENAME}")
}

#[test]
fn read_attaches_folder_hint_to_the_observation() {
    let sandbox = FileSandbox::new();
    sandbox
        .tools
        .write_file(&hint_path("sub"), "use tabs")
        .unwrap();
    sandbox.tools.write_file("sub/a.txt", "halo").unwrap();
    let rt = run_reads(&sandbox, &["sub/a.txt"]);
    let observation = &tool_contents(&rt)[0];
    assert!(observation.starts_with("<untrusted_file>\n1: halo\n"));
    assert!(observation.contains(&format!("{HEADER_PREFIX}sub/AGENTS.md]\nuse tabs")));
}

#[test]
fn hint_is_attached_once_per_folder() {
    let sandbox = FileSandbox::new();
    sandbox
        .tools
        .write_file(&hint_path("sub"), "use tabs")
        .unwrap();
    sandbox.tools.write_file("sub/a.txt", "one").unwrap();
    sandbox.tools.write_file("sub/b.txt", "two").unwrap();
    let rt = run_reads(&sandbox, &["sub/a.txt", "sub/b.txt"]);
    let contents = tool_contents(&rt);
    assert!(contents[0].contains(HEADER_PREFIX));
    assert_eq!(contents[1], fence_untrusted_content("file", "1: two\n"));
}

#[test]
fn folder_without_hint_adds_nothing() {
    let sandbox = FileSandbox::new();
    sandbox.tools.write_file("plain/a.txt", "halo").unwrap();
    let rt = run_reads(&sandbox, &["plain/a.txt"]);
    assert_eq!(
        tool_contents(&rt)[0],
        fence_untrusted_content("file", "1: halo\n")
    );
}

#[test]
fn nested_path_collects_ancestor_hints_outermost_first() {
    let sandbox = FileSandbox::new();
    sandbox
        .tools
        .write_file(HINT_FILENAME, "root rule")
        .unwrap();
    sandbox.tools.write_file(&hint_path("a"), "a rule").unwrap();
    sandbox
        .tools
        .write_file(&hint_path("a/b"), "b rule")
        .unwrap();
    sandbox.tools.write_file("a/b/c.txt", "deep").unwrap();
    let rt = run_reads(&sandbox, &["a/b/c.txt"]);
    let observation = &tool_contents(&rt)[0];
    let root = observation.find("root rule").unwrap();
    let outer = observation.find("a rule").unwrap();
    let inner = observation.find("b rule").unwrap();
    assert!(root < outer && outer < inner);
}

#[test]
fn ancestor_hint_is_not_repeated_for_sibling_folder() {
    let sandbox = FileSandbox::new();
    sandbox.tools.write_file(&hint_path("a"), "a rule").unwrap();
    sandbox
        .tools
        .write_file(&hint_path("a/b"), "b rule")
        .unwrap();
    sandbox.tools.write_file("a/b/c.txt", "one").unwrap();
    sandbox.tools.write_file("a/d/e.txt", "two").unwrap();
    let rt = run_reads(&sandbox, &["a/b/c.txt", "a/d/e.txt"]);
    assert_eq!(
        tool_contents(&rt)[1],
        fence_untrusted_content("file", "1: two\n")
    );
}

#[test]
fn oversized_hint_is_truncated_with_marker() {
    let sandbox = FileSandbox::new();
    let oversized = "x".repeat(MAX_HINT_CHARS * 2);
    sandbox
        .tools
        .write_file(&hint_path("big"), &oversized)
        .unwrap();
    sandbox.tools.write_file("big/a.txt", "halo").unwrap();
    let rt = run_reads(&sandbox, &["big/a.txt"]);
    let observation = &tool_contents(&rt)[0];
    assert!(observation.contains("truncated"));
    assert!(observation.chars().count() < MAX_HINT_CHARS + 500);
}

#[test]
fn path_outside_jail_gets_error_and_no_hint() {
    let sandbox = FileSandbox::new();
    let outside = sandbox.outside();
    std::fs::write(outside.join(HINT_FILENAME), "leak").unwrap();
    let rt = run_reads(&sandbox, &["../../outside/secret.txt"]);
    let observation = &tool_contents(&rt)[0];
    assert!(!observation.contains("leak"));
    assert!(!observation.contains(HEADER_PREFIX));
}

#[test]
fn symlinked_hint_file_is_not_loaded() {
    let sandbox = FileSandbox::new();
    let outside = sandbox.outside();
    sandbox.tools.write_file("link/a.txt", "halo").unwrap();
    let link = sandbox.tools.workspace.join("link").join(HINT_FILENAME);
    symlink(outside.join("secret.txt"), link).unwrap();
    let rt = run_reads(&sandbox, &["link/a.txt"]);
    assert_eq!(
        tool_contents(&rt)[0],
        fence_untrusted_content("file", "1: halo\n")
    );
}

#[test]
fn hint_is_attached_on_write_observations() {
    let sandbox = FileSandbox::new();
    sandbox
        .tools
        .write_file(&hint_path("w"), "write rule")
        .unwrap();
    let tools = sandbox.tools.clone();
    let call = reply_with_call("write_file", json!({"path": "w/new.txt", "content": "x"}));
    let (mut rt, _, _) = run_configured(vec![call], TICKS, |rt| rt.with_files(tools));
    rt.allow_pending(false, Instant::now());
    assert!(tool_contents(&rt)[0].contains("write rule"));
}
