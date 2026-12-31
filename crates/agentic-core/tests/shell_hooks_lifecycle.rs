use agentic_core::shell_hooks::{
    ConsentFuture, ConsentPort, ConsentStore, HookEvent, HookOutcome, LifecycleCall, ShellHooks,
    parse_hooks,
};
use serde_json::{Value, json};
use tempfile::TempDir;

const SECRET: &str = "sk-abcdefghijklmnopqrstuvwxyz123456";

struct Always(bool);

impl ConsentPort for Always {
    fn approve(&self, _event: HookEvent, _command: &str) -> ConsentFuture<'_> {
        let answer = self.0;
        Box::pin(async move { answer })
    }
}

fn hooks_running(dir: &TempDir, event: HookEvent, script_body: &str) -> ShellHooks {
    let script = dir.path().join("hook.sh");
    std::fs::write(&script, script_body).unwrap();
    let command = format!("sh {}", script.display());
    let config = json!({ event.as_str(): [{"command": command}] });
    ShellHooks::new(parse_hooks(&config), ConsentStore::new(dir.path()))
}

fn call<'a>(dir: &'a TempDir, event: HookEvent, answer: Option<&'a str>) -> LifecycleCall<'a> {
    LifecycleCall {
        event,
        task: "write the report",
        final_answer: answer,
        stop_attempt: 1,
        session_id: "session-1",
        cwd: dir.path(),
    }
}

#[test]
fn parse_hooks_reads_session_start_and_stop() {
    let config = json!({
        "session_start": [{"command": "echo a"}],
        "stop": [{"command": "echo b"}]
    });
    let events: Vec<HookEvent> = parse_hooks(&config).iter().map(|spec| spec.event).collect();
    assert_eq!(events, [HookEvent::SessionStart, HookEvent::Stop]);
}

#[tokio::test]
async fn session_start_returns_context_and_redacts_the_task_payload() {
    let dir = TempDir::new().unwrap();
    let capture = dir.path().join("payload.json");
    let body = format!(
        "cat > {}\necho '{{\"context\": \"use metric units\"}}'\n",
        capture.display()
    );
    let hooks = hooks_running(&dir, HookEvent::SessionStart, &body);
    let task = format!("deploy with {SECRET}");
    let mut lifecycle = call(&dir, HookEvent::SessionStart, None);
    lifecycle.task = &task;
    let outcome = hooks.run_lifecycle(lifecycle, &Always(true)).await;
    assert_eq!(outcome, HookOutcome::Context("use metric units".into()));
    let text = std::fs::read_to_string(&capture).unwrap();
    assert!(!text.contains(SECRET));
    let payload: Value = serde_json::from_str(&text).unwrap();
    assert_eq!(payload["hook_event_name"], "session_start");
}

#[tokio::test]
async fn stop_exit_code_two_blocks_with_stderr_and_redacted_answer() {
    let dir = TempDir::new().unwrap();
    let capture = dir.path().join("stop.json");
    let body = format!(
        "cat > {}\necho 'tests missing' >&2\nexit 2\n",
        capture.display()
    );
    let hooks = hooks_running(&dir, HookEvent::Stop, &body);
    let answer = format!("finished {SECRET}");
    let outcome = hooks
        .run_lifecycle(call(&dir, HookEvent::Stop, Some(&answer)), &Always(true))
        .await;
    assert_eq!(outcome, HookOutcome::Block("tests missing".into()));
    let text = std::fs::read_to_string(&capture).unwrap();
    assert!(!text.contains(SECRET));
    let payload: Value = serde_json::from_str(&text).unwrap();
    assert_eq!(payload["stop_attempt"], 1);
}

#[tokio::test]
async fn stop_exit_zero_proceeds() {
    let dir = TempDir::new().unwrap();
    let hooks = hooks_running(&dir, HookEvent::Stop, "exit 0\n");
    let outcome = hooks
        .run_lifecycle(call(&dir, HookEvent::Stop, Some("ok")), &Always(true))
        .await;
    assert_eq!(outcome, HookOutcome::Proceed);
}

#[tokio::test]
async fn unapproved_lifecycle_hooks_are_skipped() {
    let dir = TempDir::new().unwrap();
    let marker = dir.path().join("ran");
    let body = format!("touch {}\nexit 2\n", marker.display());
    let hooks = hooks_running(&dir, HookEvent::Stop, &body);
    let outcome = hooks
        .run_lifecycle(call(&dir, HookEvent::Stop, Some("ok")), &Always(false))
        .await;
    assert_eq!(outcome, HookOutcome::Proceed);
    assert!(!marker.exists());
}

#[tokio::test]
async fn lifecycle_hooks_time_out_without_blocking() {
    let dir = TempDir::new().unwrap();
    let script = dir.path().join("slow.sh");
    std::fs::write(&script, "sleep 5\nexit 2\n").unwrap();
    let command = format!("sh {}", script.display());
    let config = json!({"stop": [{"command": command, "timeout": 1}]});
    let hooks = ShellHooks::new(parse_hooks(&config), ConsentStore::new(dir.path()));
    let outcome = hooks
        .run_lifecycle(call(&dir, HookEvent::Stop, Some("ok")), &Always(true))
        .await;
    assert_eq!(outcome, HookOutcome::Proceed);
}
