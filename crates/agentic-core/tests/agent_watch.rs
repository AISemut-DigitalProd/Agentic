#[path = "support/fake_clock.rs"]
mod fake_clock;
#[path = "support/recording_ui.rs"]
mod recording_ui;
#[path = "support/replies.rs"]
mod replies;
#[path = "support/stub_ports.rs"]
mod stub_ports;
#[path = "support/watch_fakes.rs"]
mod watch_fakes;

use std::sync::Arc;
use std::sync::mpsc::channel;
use std::time::{Duration, Instant};

use agentic_core::agent::{AgentRuntime, NO_WATCHES, WATCH_UNAVAILABLE};
use agentic_core::approval::Approvals;
use agentic_core::scheduler::Scheduler;
use agentic_core::watch::{WatchChecker, WatchService, WatchStore};
use fake_clock::FakeClock;
use recording_ui::RecordingUi;
use replies::{reply_with_call, text_reply};
use serde_json::json;
use stub_ports::{PageStub, QueueLlm, Runtime, tool_contents};
use tempfile::TempDir;
use watch_fakes::{FakeLight, FakeNotifier};

const TICKS: u32 = 40;
const STEP: Duration = Duration::from_secs(2);
const START: u64 = 1_000;
const DUE_AFTER_SECS: u64 = 61;
const CHEAP_PAGE: &str = r#"<span class="price">Rp 499.000</span>"#;

fn drive(rt: &mut Runtime, start: Instant) {
    for tick in 0..TICKS {
        rt.tick(start + STEP * tick);
    }
}

struct Setup {
    rt: Runtime,
    llm: QueueLlm,
    ui: RecordingUi,
    clock: FakeClock,
    notifier: FakeNotifier,
    _dir: TempDir,
}

fn setup() -> Setup {
    let dir = TempDir::new().unwrap();
    let clock = FakeClock::at(START, 0);
    let scheduler = Scheduler::new(dir.path().join("jobs.json"), Arc::new(clock.clone()));
    let store = WatchStore::new(dir.path().join("watches.json"));
    let checker = WatchChecker::new(Arc::new(FakeLight::page(CHEAP_PAGE)), None);
    let notifier = FakeNotifier::default();
    let service = WatchService::new(
        scheduler.clone(),
        store,
        checker,
        Arc::new(notifier.clone()),
    );
    let (ui, llm) = (RecordingUi::default(), QueueLlm::default());
    let (_sender, receiver) = channel();
    let rt = AgentRuntime::new(PageStub, llm.clone(), ui.clone(), receiver)
        .with_approvals(Approvals {
            auto_allow: true,
            ..Approvals::default()
        })
        .with_scheduler(scheduler)
        .with_watch(service);
    Setup {
        rt,
        llm,
        ui,
        clock,
        notifier,
        _dir: dir,
    }
}

#[test]
fn watch_page_adds_lists_and_stops() {
    let mut s = setup();
    s.llm.0.lock().unwrap().extend([
        reply_with_call("watch_page", json!({"op": "list"})),
        reply_with_call(
            "watch_page",
            json!({
                "url": "https://shop.test/item",
                "selector": ".price",
                "condition": "harga di bawah 500000",
                "interval_secs": 120
            }),
        ),
        reply_with_call("watch_page", json!({"op": "list"})),
        reply_with_call("watch_page", json!({"op": "stop", "id": "job-1"})),
        reply_with_call(
            "watch_page",
            json!({"url": "https://shop.test/item", "selector": ".price", "condition": "terserah"}),
        ),
        text_reply("selesai"),
    ]);
    let start = Instant::now();
    s.rt.start("SYS", "pantau", start);
    drive(&mut s.rt, start);
    let contents = tool_contents(&s.rt);
    assert_eq!(contents[0], NO_WATCHES);
    assert!(contents[1].starts_with("Watch job-1 created: https://shop.test/item every 120s"));
    assert!(contents[2].starts_with("[job-1] https://shop.test/item"));
    assert_eq!(contents[3], "Watch job-1 stopped.");
    assert!(contents[4].starts_with("Failed to create watch:"));
}

#[test]
fn due_watch_job_runs_check_and_notifies_without_starting_a_run() {
    let mut s = setup();
    s.llm.0.lock().unwrap().extend([
        reply_with_call(
            "watch_page",
            json!({
                "url": "https://shop.test/item",
                "selector": ".price",
                "condition": "harga di bawah 500000",
                "interval_secs": 60
            }),
        ),
        reply_with_call("done", json!({"summary": "ok"})),
        reply_with_call("done", json!({"summary": "ok"})),
    ]);
    let start = Instant::now();
    s.rt.start("SYS", "pantau", start);
    drive(&mut s.rt, start);
    assert!(!s.rt.state.running);

    s.clock.set(START + DUE_AFTER_SECS);
    s.rt.tick(start + STEP * TICKS);
    assert!(!s.rt.state.running);
    assert_eq!(s.notifier.sent.lock().unwrap().len(), 1);
    assert!(
        s.ui.lines()
            .iter()
            .any(|l| l.contains("Page watch check: job-1"))
    );
}

#[test]
fn watch_page_without_a_service_reports_it_is_unavailable() {
    let (ui, llm) = (RecordingUi::default(), QueueLlm::default());
    llm.0.lock().unwrap().extend([
        reply_with_call("watch_page", json!({"op": "list"})),
        text_reply("ok"),
    ]);
    let (_sender, receiver) = channel();
    let mut rt = AgentRuntime::new(PageStub, llm, ui, receiver);
    let start = Instant::now();
    rt.start("SYS", "pantau", start);
    drive(&mut rt, start);
    assert_eq!(tool_contents(&rt)[0], WATCH_UNAVAILABLE);
}
