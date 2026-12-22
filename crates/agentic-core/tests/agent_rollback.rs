#[path = "support/file_support.rs"]
mod file_support;
#[path = "support/recording_ui.rs"]
mod recording_ui;
#[path = "support/replies.rs"]
mod replies;
#[path = "shadow_support/mod.rs"]
mod shadow_support;
#[path = "support/stub_ports.rs"]
mod stub_ports;

use std::fs;
use std::sync::Arc;
use std::sync::mpsc::channel;
use std::time::Instant;

use agentic_core::agent::{AgentRuntime, NO_CHECKPOINTS, ROLLBACK_UNAVAILABLE};
use agentic_core::approval::Approvals;
use agentic_core::checkpoint::ShadowCheckpoints;
use agentic_core::llm::ChatReply;
use file_support::FileSandbox;
use recording_ui::RecordingUi;
use replies::reply_with_call;
use serde_json::json;
use shadow_support::FakeGit;
use stub_ports::{PageStub, QueueLlm, Runtime, tool_contents};

const TICKS: usize = 30;
const SHADOW_DIR: &str = "shadow";
const ORIGINAL: &str = "old";
const REWRITTEN: &str = "new";

struct Setup {
    sandbox: FileSandbox,
    rt: Runtime,
}

fn shadow_for(sandbox: &FileSandbox) -> Arc<ShadowCheckpoints> {
    Arc::new(ShadowCheckpoints::new(
        sandbox.dir.path().join(SHADOW_DIR),
        sandbox.tools.workspace.clone(),
        Box::new(FakeGit::default()),
    ))
}

fn run(replies: Vec<ChatReply>, with_shadow: bool, auto_allow: bool) -> Setup {
    let sandbox = FileSandbox::new();
    fs::create_dir_all(&sandbox.tools.workspace).unwrap();
    fs::write(sandbox.tools.workspace.join("a.txt"), ORIGINAL).unwrap();
    let (ui, llm) = (RecordingUi::default(), QueueLlm::default());
    llm.0.lock().unwrap().extend(replies);
    let (_sender, receiver) = channel();
    let mut rt = AgentRuntime::new(PageStub, llm, ui, receiver)
        .with_files(sandbox.tools.clone())
        .with_approvals(Approvals {
            auto_allow,
            ..Approvals::default()
        });
    if with_shadow {
        rt = rt.with_shadow(shadow_for(&sandbox));
    }
    let now = Instant::now();
    rt.start("SYS", "task", now);
    for _ in 0..TICKS {
        rt.tick(now);
    }
    Setup { sandbox, rt }
}

fn write_call(path: &str, content: &str) -> ChatReply {
    reply_with_call("write_file", json!({"path": path, "content": content}))
}

#[test]
fn rollback_tool_restores_overwritten_and_removes_created_files() {
    let replies = vec![
        write_call("a.txt", REWRITTEN),
        write_call("b.txt", REWRITTEN),
        reply_with_call("rollback", json!({"op": "list"})),
        reply_with_call("rollback", json!({"op": "to_step", "step": 1})),
        reply_with_call("rollback", json!({"op": "list"})),
    ];
    let setup = run(replies, true, true);
    let workspace = &setup.sandbox.tools.workspace;
    assert_eq!(
        fs::read_to_string(workspace.join("a.txt")).unwrap(),
        ORIGINAL
    );
    assert!(!workspace.join("b.txt").exists());
    let observations = tool_contents(&setup.rt);
    assert!(observations[2].contains("step 1: a.txt"));
    assert!(observations[2].contains("step 2: b.txt"));
    assert!(observations[3].contains("1 restored, 1 removed, 0 failed"));
    assert_eq!(observations[4], NO_CHECKPOINTS);
}

#[test]
fn rollback_without_shadow_reports_unavailable() {
    let replies = vec![reply_with_call("rollback", json!({"op": "list"}))];
    let setup = run(replies, false, true);
    assert_eq!(tool_contents(&setup.rt)[0], ROLLBACK_UNAVAILABLE);
}

#[test]
fn rollback_to_step_without_step_asks_for_one() {
    let replies = vec![reply_with_call("rollback", json!({"op": "to_step"}))];
    let setup = run(replies, true, true);
    assert!(tool_contents(&setup.rt)[0].contains("step number"));
}

#[test]
fn destructive_rollback_waits_for_approval_but_list_does_not() {
    let to_step = vec![reply_with_call(
        "rollback",
        json!({"op": "to_step", "step": 1}),
    )];
    let pending = run(to_step, true, false);
    assert!(pending.rt.state.pending_approval.is_some());
    let list = vec![reply_with_call("rollback", json!({"op": "list"}))];
    let listed = run(list, true, false);
    assert!(listed.rt.state.pending_approval.is_none());
    assert_eq!(tool_contents(&listed.rt)[0], NO_CHECKPOINTS);
}
