#[path = "support/fake_workers.rs"]
mod fake_workers;
#[path = "support/recording_ui.rs"]
mod recording_ui;
#[path = "support/replies.rs"]
mod replies;
#[path = "support/stub_ports.rs"]
mod stub_ports;

use std::sync::Arc;
use std::sync::mpsc::{Sender, channel};
use std::thread::sleep;
use std::time::{Duration, Instant};

use agentic_core::agent::{
    AgentRuntime, BACKGROUND_CANCELLED, BACKGROUND_RUNNING, CompletionEvent,
};
use agentic_core::approval::Approvals;
use agentic_core::delegate::{BackgroundDelegates, DelegateRunner};
use agentic_core::llm::ModelSpec;
use agentic_core::settings::AgentSettings;
use fake_workers::FakeWorkers;
use recording_ui::RecordingUi;
use replies::{reply_with_call, text_reply};
use serde_json::json;
use stub_ports::{PageStub, QueueLlm, Runtime, tool_contents};

const STEP: Duration = Duration::from_secs(1);
const SETTLE: Duration = Duration::from_millis(100);
const HANDLE: &str = "bg-1";

fn runtime(tokio: &tokio::runtime::Runtime, workers: &FakeWorkers) -> (Runtime, QueueLlm) {
    let llm = QueueLlm::default();
    let (sender, receiver): (Sender<CompletionEvent>, _) = channel();
    let settings = AgentSettings {
        models: vec![ModelSpec {
            label: "w".into(),
            ..ModelSpec::default()
        }],
        ..AgentSettings::default()
    };
    let port = Arc::new(workers.clone());
    let runner = DelegateRunner::new(port.clone(), settings, tokio.handle().clone(), sender);
    let background = BackgroundDelegates::new(port, tokio.handle().clone());
    let rt = AgentRuntime::new(PageStub, llm.clone(), RecordingUi::default(), receiver)
        .with_approvals(Approvals {
            auto_allow: true,
            ..Approvals::default()
        })
        .with_delegate(runner)
        .with_background(background);
    (rt, llm)
}

fn run_ticks(rt: &mut Runtime, start: Instant, count: u32) {
    for tick in 0..count {
        rt.tick(start + STEP * tick);
    }
}

#[test]
fn background_start_poll_and_cancel_return_observations() {
    let tokio = tokio::runtime::Runtime::new().unwrap();
    let workers = FakeWorkers::default();
    let (mut rt, llm) = runtime(&tokio, &workers);
    llm.0.lock().unwrap().extend([
        reply_with_call("delegate_task", json!({"goal": "g", "background": true})),
        reply_with_call("delegate_task", json!({"poll": HANDLE})),
        reply_with_call("delegate_task", json!({"cancel": HANDLE})),
        text_reply("ok"),
    ]);
    let start = Instant::now();
    rt.start("SYS", "x", start);
    run_ticks(&mut rt, start, 10);
    let contents = tool_contents(&rt);
    assert!(contents[0].contains(HANDLE));
    assert_eq!(contents[1], BACKGROUND_RUNNING.replace("{handle}", HANDLE));
    assert_eq!(
        contents[2],
        BACKGROUND_CANCELLED.replace("{handle}", HANDLE)
    );
}

#[test]
fn finished_background_report_joins_the_next_turn() {
    let tokio = tokio::runtime::Runtime::new().unwrap();
    let workers = FakeWorkers::default();
    let (mut rt, llm) = runtime(&tokio, &workers);
    llm.0.lock().unwrap().extend([
        reply_with_call("delegate_task", json!({"goal": "g", "background": true})),
        text_reply("ok"),
    ]);
    let start = Instant::now();
    rt.start("SYS", "x", start);
    run_ticks(&mut rt, start, 6);
    workers.release.add_permits(1);
    sleep(SETTLE);
    rt.stop();
    rt.start("SYS", "next", start);
    let carried = rt.state.messages.iter().any(|message| {
        message["content"]
            .as_str()
            .is_some_and(|text| text.contains("[Background delegate bg-1 finished]"))
    });
    assert!(carried);
}
