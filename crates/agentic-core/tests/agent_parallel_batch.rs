#[path = "support/file_support.rs"]
mod file_support;
#[path = "support/recording_ui.rs"]
mod recording_ui;
#[path = "support/replies.rs"]
mod replies;
#[path = "support/stub_ports.rs"]
mod stub_ports;

use std::sync::mpsc::channel;
use std::time::Instant;

use agentic_core::agent::{AgentRuntime, MAX_PARALLEL_READS};
use agentic_core::llm::{ChatReply, ToolCall};
use agentic_core::safety::fence_untrusted_content;
use file_support::FileSandbox;
use recording_ui::RecordingUi;
use replies::{MODEL_LABEL, text_reply};
use serde_json::{Value, json};
use stub_ports::{PageStub, QueueLlm, Runtime, tool_contents};

const TICKS: usize = 16;
const FINAL_TEXT: &str = "selesai";

fn read(path: &str) -> (&'static str, Value) {
    ("read_file", json!({ "path": path }))
}

fn batch_reply(calls: &[(&str, Value)]) -> ChatReply {
    ChatReply {
        tool_calls: calls
            .iter()
            .enumerate()
            .map(|(index, (name, arguments))| ToolCall {
                id: format!("call_{index}"),
                name: (*name).to_string(),
                arguments: arguments.clone(),
            })
            .collect(),
        model: MODEL_LABEL.into(),
        used_native_tools: true,
        ..Default::default()
    }
}

fn sandbox_with(files: &[&str]) -> FileSandbox {
    let sandbox = FileSandbox::new();
    for name in files {
        sandbox.tools.write_file(name, name).unwrap();
    }
    sandbox
}

fn run_counting(sandbox: &FileSandbox, calls: &[(&str, Value)]) -> (Runtime, Vec<usize>) {
    let (ui, llm) = (RecordingUi::default(), QueueLlm::default());
    llm.0
        .lock()
        .unwrap()
        .extend([batch_reply(calls), text_reply(FINAL_TEXT)]);
    let (_sender, receiver) = channel();
    let mut rt = AgentRuntime::new(PageStub, llm, ui, receiver).with_files(sandbox.tools.clone());
    let now = Instant::now();
    rt.start("SYS", "task", now);
    let mut counts = Vec::new();
    for _ in 0..TICKS {
        rt.tick(now);
        counts.push(tool_contents(&rt).len());
    }
    (rt, counts)
}

fn tool_call_ids(rt: &Runtime) -> Vec<String> {
    rt.state
        .messages
        .iter()
        .filter(|message| message["role"] == "tool")
        .map(|message| {
            message["tool_call_id"]
                .as_str()
                .unwrap_or_default()
                .to_string()
        })
        .collect()
}

fn expected_ids(count: usize) -> Vec<String> {
    (0..count).map(|index| format!("call_{index}")).collect()
}

#[test]
fn disjoint_reads_settle_together_in_call_order() {
    let names = ["a.txt", "b.txt", "c.txt"];
    let sandbox = sandbox_with(&names);
    let calls: Vec<_> = names.iter().map(|name| read(name)).collect();
    let (rt, counts) = run_counting(&sandbox, &calls);
    assert!(counts.iter().all(|count| [0, 3].contains(count)));
    let expected: Vec<String> = names
        .iter()
        .map(|name| fence_untrusted_content("file", &format!("1: {name}\n")))
        .collect();
    assert_eq!(tool_contents(&rt), expected);
    assert_eq!(tool_call_ids(&rt), expected_ids(3));
    assert!(rt.state.verified);
}

#[test]
fn batches_beyond_the_concurrency_cap_keep_order() {
    let names: Vec<String> = (0..MAX_PARALLEL_READS + 3)
        .map(|index| format!("f{index}.txt"))
        .collect();
    let refs: Vec<&str> = names.iter().map(String::as_str).collect();
    let sandbox = sandbox_with(&refs);
    let calls: Vec<_> = refs.iter().map(|name| read(name)).collect();
    let (rt, counts) = run_counting(&sandbox, &calls);
    assert!(counts.iter().all(|count| [0, names.len()].contains(count)));
    let expected: Vec<String> = names
        .iter()
        .map(|name| fence_untrusted_content("file", &format!("1: {name}\n")))
        .collect();
    assert_eq!(tool_contents(&rt), expected);
    assert_eq!(tool_call_ids(&rt), expected_ids(names.len()));
}

#[test]
fn overlapping_reads_run_one_per_step() {
    let sandbox = sandbox_with(&["notes/a.txt"]);
    let listing = ("list_dir", json!({ "path": "notes" }));
    let (rt, counts) = run_counting(&sandbox, &[read("notes/a.txt"), listing]);
    assert!(counts.contains(&1));
    let contents = tool_contents(&rt);
    assert_eq!(contents.len(), 2);
    assert_eq!(
        contents[0],
        fence_untrusted_content("file", "1: notes/a.txt\n")
    );
    assert!(contents[1].contains("a.txt"));
    assert_eq!(tool_call_ids(&rt), expected_ids(2));
}

#[test]
fn write_tool_keeps_the_batch_sequential() {
    let sandbox = sandbox_with(&["a.txt"]);
    let write = ("write_file", json!({ "path": "b.txt", "content": "x" }));
    let (rt, counts) = run_counting(&sandbox, &[read("a.txt"), write]);
    assert!(counts.contains(&1));
    assert!(rt.state.pending_approval.is_some());
    assert_eq!(
        tool_contents(&rt),
        vec![fence_untrusted_content("file", "1: a.txt\n")]
    );
}

#[test]
fn unclear_scope_call_is_a_barrier() {
    let names = ["a.txt", "b.txt", "c.txt", "d.txt"];
    let sandbox = sandbox_with(&names);
    let barrier = ("list_workspace_files", json!({}));
    let calls = vec![
        read("a.txt"),
        read("b.txt"),
        barrier,
        read("c.txt"),
        read("d.txt"),
    ];
    let (rt, counts) = run_counting(&sandbox, &calls);
    assert!(counts.iter().all(|count| [0, 2, 3, 5].contains(count)));
    assert!(counts.contains(&2) && counts.contains(&3));
    let contents = tool_contents(&rt);
    assert_eq!(contents.len(), 5);
    assert_eq!(contents[3], fence_untrusted_content("file", "1: c.txt\n"));
    assert_eq!(tool_call_ids(&rt), expected_ids(5));
}
