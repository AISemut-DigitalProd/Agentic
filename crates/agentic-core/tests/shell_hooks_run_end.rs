use agentic_core::shell_hooks::{
    ConsentFuture, ConsentPort, ConsentStore, HookCall, HookEvent, RunEndCall, RunStepSummary,
    ShellHooks, parse_hooks,
};
use serde_json::{Value, json};
use tempfile::TempDir;

const SECRET: &str = "sk-abcdefghijklmnopqrstuvwxyz123456";
const CAPTURE_SCRIPT: &str = "cat > \"$1\"\n";

struct AlwaysAllow;

impl ConsentPort for AlwaysAllow {
    fn approve(&self, _event: HookEvent, _command: &str) -> ConsentFuture<'_> {
        Box::pin(async { true })
    }
}

fn capture_hooks(dir: &TempDir, event_key: &str, output: &str) -> ShellHooks {
    let script = dir.path().join("capture.sh");
    std::fs::write(&script, CAPTURE_SCRIPT).unwrap();
    let command = format!("sh {} {output}", script.display());
    let config = json!({ event_key: [{"command": command}] });
    ShellHooks::new(parse_hooks(&config), ConsentStore::new(dir.path()))
}

#[tokio::test]
async fn run_end_payload_carries_status_answer_and_steps() {
    let dir = TempDir::new().unwrap();
    let output = dir.path().join("payload.json");
    let hooks = capture_hooks(&dir, "run_end", output.to_str().unwrap());
    assert!(hooks.has_run_end_hook());
    let steps = [RunStepSummary {
        tool: "memory".into(),
        line: "memory list".into(),
    }];
    let answer = format!("done with {SECRET}");
    let call = RunEndCall {
        status: "Done",
        final_answer: Some(&answer),
        steps: &steps,
        session_id: "session-1",
        cwd: dir.path(),
    };
    hooks.run_end(call, &AlwaysAllow).await;
    let text = std::fs::read_to_string(&output).unwrap();
    assert!(!text.contains(SECRET));
    let payload: Value = serde_json::from_str(&text).unwrap();
    assert_eq!(payload["hook_event_name"], "run_end");
    assert_eq!(payload["status"], "Done");
    assert_eq!(payload["steps"][0]["tool"], "memory");
}

#[tokio::test]
async fn tool_payload_redacts_secret_arguments() {
    let dir = TempDir::new().unwrap();
    let output = dir.path().join("tool.json");
    let hooks = capture_hooks(&dir, "pre_tool_call", output.to_str().unwrap());
    let input = json!({"header": format!("Authorization: Bearer {SECRET}"), "key": SECRET});
    let call = HookCall {
        event: HookEvent::PreToolCall,
        tool_name: "http",
        tool_input: &input,
        session_id: "session-1",
        cwd: dir.path(),
    };
    hooks.run(call, &AlwaysAllow).await;
    let text = std::fs::read_to_string(&output).unwrap();
    assert!(!text.contains(SECRET));
    assert!(text.contains("tool_input"));
}

#[tokio::test]
async fn run_end_skips_unapproved_hooks() {
    struct Deny;
    impl ConsentPort for Deny {
        fn approve(&self, _event: HookEvent, _command: &str) -> ConsentFuture<'_> {
            Box::pin(async { false })
        }
    }
    let dir = TempDir::new().unwrap();
    let output = dir.path().join("skipped.json");
    let hooks = capture_hooks(&dir, "run_end", output.to_str().unwrap());
    let call = RunEndCall {
        status: "Done",
        final_answer: None,
        steps: &[],
        session_id: "s",
        cwd: dir.path(),
    };
    hooks.run_end(call, &Deny).await;
    assert!(!output.exists());
}
