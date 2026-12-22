use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

use agentic_core::shell_hooks::{
    ConsentFuture, ConsentPort, ConsentStore, HookCall, HookEvent, HookOutcome, ShellHooks,
    parse_hooks,
};
use serde_json::{Value, json};
use tempfile::TempDir;

struct CountingConsent {
    answer: bool,
    asked: AtomicUsize,
}

impl CountingConsent {
    fn new(answer: bool) -> Self {
        Self {
            answer,
            asked: AtomicUsize::new(0),
        }
    }

    fn asked(&self) -> usize {
        self.asked.load(Ordering::SeqCst)
    }
}

impl ConsentPort for CountingConsent {
    fn approve(&self, _event: HookEvent, _command: &str) -> ConsentFuture<'_> {
        self.asked.fetch_add(1, Ordering::SeqCst);
        let answer = self.answer;
        Box::pin(async move { answer })
    }
}

fn write_script(dir: &Path, name: &str, body: &str) -> PathBuf {
    let path = dir.join(name);
    std::fs::write(&path, body).unwrap();
    path
}

fn hooks_for(dir: &TempDir, script_body: &str, extra: Value) -> ShellHooks {
    let script = write_script(dir.path(), "hook.sh", script_body);
    let mut entry = json!({"command": format!("sh {}", script.display())});
    entry
        .as_object_mut()
        .unwrap()
        .extend(extra.as_object().unwrap().clone());
    let config = json!({"pre_tool_call": [entry.clone()], "post_tool_call": [entry]});
    ShellHooks::new(parse_hooks(&config), ConsentStore::new(dir.path()))
}

async fn run_event(
    hooks: &ShellHooks,
    dir: &TempDir,
    event: HookEvent,
    tool: &str,
    port: &CountingConsent,
) -> HookOutcome {
    let input = json!({"path": "a.txt"});
    let call = HookCall {
        event,
        tool_name: tool,
        tool_input: &input,
        session_id: "session-1",
        cwd: dir.path(),
    };
    hooks.run(call, port).await
}

#[tokio::test]
async fn exit_code_two_blocks_with_stderr_message() {
    let dir = TempDir::new().unwrap();
    let hooks = hooks_for(&dir, "echo denied >&2\nexit 2\n", json!({}));
    let port = CountingConsent::new(true);
    let outcome = run_event(&hooks, &dir, HookEvent::PreToolCall, "write_file", &port).await;
    assert_eq!(outcome, HookOutcome::Block("denied".to_string()));
}

#[tokio::test]
async fn json_block_and_modify_dialects_are_honored() {
    let dir = TempDir::new().unwrap();
    let port = CountingConsent::new(true);
    let blocker = hooks_for(
        &dir,
        "echo '{\"decision\":\"block\",\"reason\":\"no way\"}'\n",
        json!({}),
    );
    let blocked = run_event(&blocker, &dir, HookEvent::PreToolCall, "t", &port).await;
    assert_eq!(blocked, HookOutcome::Block("no way".to_string()));
    let modifier = hooks_for(
        &dir,
        "echo '{\"action\":\"modify\",\"args\":{\"path\":\"b.txt\"}}'\n",
        json!({}),
    );
    let modified = run_event(&modifier, &dir, HookEvent::PreToolCall, "t", &port).await;
    assert_eq!(modified, HookOutcome::Modify(json!({"path": "b.txt"})));
}

#[tokio::test]
async fn matcher_limits_hooks_to_matching_tools() {
    let dir = TempDir::new().unwrap();
    let hooks = hooks_for(&dir, "exit 2\n", json!({"matcher": "write_.*"}));
    let port = CountingConsent::new(true);
    let read = run_event(&hooks, &dir, HookEvent::PreToolCall, "read_file", &port).await;
    assert_eq!(read, HookOutcome::Proceed);
    let write = run_event(&hooks, &dir, HookEvent::PreToolCall, "write_file", &port).await;
    assert!(matches!(write, HookOutcome::Block(_)));
}

#[tokio::test]
async fn timeout_fails_open_unless_fail_closed() {
    let dir = TempDir::new().unwrap();
    let port = CountingConsent::new(true);
    let open = hooks_for(&dir, "sleep 5\n", json!({"timeout": 1}));
    let proceeded = run_event(&open, &dir, HookEvent::PreToolCall, "t", &port).await;
    assert_eq!(proceeded, HookOutcome::Proceed);
    let closed = hooks_for(
        &dir,
        "sleep 5\n",
        json!({"timeout": 1, "fail_closed": true}),
    );
    let blocked = run_event(&closed, &dir, HookEvent::PreToolCall, "t", &port).await;
    match blocked {
        HookOutcome::Block(message) => assert!(message.contains("failed closed")),
        other => panic!("expected block, got {other:?}"),
    }
}

#[tokio::test]
async fn consent_is_asked_once_then_remembered() {
    let dir = TempDir::new().unwrap();
    let hooks = hooks_for(&dir, "exit 2\n", json!({}));
    let port = CountingConsent::new(true);
    for _ in 0..2 {
        let outcome = run_event(&hooks, &dir, HookEvent::PreToolCall, "t", &port).await;
        assert!(matches!(outcome, HookOutcome::Block(_)));
    }
    assert_eq!(port.asked(), 1);
    let reopened = hooks_for(&dir, "exit 2\n", json!({}));
    let fresh = CountingConsent::new(false);
    let outcome = run_event(&reopened, &dir, HookEvent::PreToolCall, "t", &fresh).await;
    assert!(matches!(outcome, HookOutcome::Block(_)));
    assert_eq!(fresh.asked(), 0);
}

#[tokio::test]
async fn denied_consent_skips_hook_and_is_not_stored() {
    let dir = TempDir::new().unwrap();
    let hooks = hooks_for(&dir, "exit 2\n", json!({}));
    let denying = CountingConsent::new(false);
    let outcome = run_event(&hooks, &dir, HookEvent::PreToolCall, "t", &denying).await;
    assert_eq!(outcome, HookOutcome::Proceed);
    let second = run_event(&hooks, &dir, HookEvent::PreToolCall, "t", &denying).await;
    assert_eq!(second, HookOutcome::Proceed);
    assert_eq!(denying.asked(), 2);
}

#[tokio::test]
async fn hook_receives_json_payload_on_stdin() {
    let dir = TempDir::new().unwrap();
    let captured = dir.path().join("captured.json");
    let body = format!("cat > {}\n", captured.display());
    let hooks = hooks_for(&dir, &body, json!({}));
    let port = CountingConsent::new(true);
    run_event(&hooks, &dir, HookEvent::PreToolCall, "write_file", &port).await;
    let payload: Value = serde_json::from_slice(&std::fs::read(&captured).unwrap()).unwrap();
    assert_eq!(payload["hook_event_name"], "pre_tool_call");
    assert_eq!(payload["tool_name"], "write_file");
    assert_eq!(payload["tool_input"]["path"], "a.txt");
    assert_eq!(payload["session_id"], "session-1");
}

#[tokio::test]
async fn post_tool_hook_returns_context() {
    let dir = TempDir::new().unwrap();
    let hooks = hooks_for(&dir, "echo '{\"context\":\"remember lint\"}'\n", json!({}));
    let port = CountingConsent::new(true);
    let outcome = run_event(&hooks, &dir, HookEvent::PostToolCall, "t", &port).await;
    assert_eq!(outcome, HookOutcome::Context("remember lint".to_string()));
}

#[test]
fn parse_hooks_clamps_timeout_and_ignores_invalid_entries() {
    let config = json!({
        "pre_tool_call": [
            {"command": "a", "timeout": 9999, "failClosed": true},
            {"command": ""},
            {"command": "b", "matcher": "("}
        ],
        "post_tool_call": [{"command": "c", "fail_closed": true}]
    });
    let specs = parse_hooks(&config);
    assert_eq!(specs.len(), 2);
    assert_eq!(specs[0].timeout_seconds, 300);
    assert!(specs[0].fail_closed);
    assert!(!specs[1].fail_closed);
}
