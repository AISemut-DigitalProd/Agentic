use std::sync::Arc;
use std::sync::mpsc::channel;
use std::time::{Duration, Instant};

use agentic_core::agent::AgentRuntime;
use agentic_core::approval::Approvals;
use agentic_core::scheduler::Scheduler;
use agentic_core::watch::{WatchChecker, WatchService, WatchStore};
use serde_json::json;
use tempfile::TempDir;

use super::fake_clock::FakeClock;
use super::recording_ui::RecordingUi;
use super::replies::reply_with_call;
use super::stub_ports::{PageStub, QueueLlm, Runtime};
use super::watch_fakes::{FakeLight, FakeNotifier};

pub const TICKS: u32 = 40;
pub const STEP: Duration = Duration::from_secs(2);
pub const START: u64 = 1_000;
pub const DUE_AFTER_SECS: u64 = 61;
pub const WAIT_ROUNDS: u32 = 200;
pub const WAIT_SLEEP: Duration = Duration::from_millis(10);
pub const CHECK_DELAY: Duration = Duration::from_millis(400);
pub const CHEAP_PAGE: &str = r#"<span class="price">Rp 499.000</span>"#;

pub fn drive(rt: &mut Runtime, start: Instant) {
    for tick in 0..TICKS {
        rt.tick(start + STEP * tick);
    }
}

pub fn add_price_watch(s: &mut Setup) {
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
    ]);
    let start = Instant::now();
    s.rt.start("SYS", "pantau", start);
    drive(&mut s.rt, start);
}

pub fn wait_for_check_log(s: &mut Setup, start: Instant, needle: &str) {
    for round in 0..WAIT_ROUNDS {
        s.rt.tick(start + STEP * (TICKS + round));
        if s.ui.lines().iter().any(|line| line.contains(needle)) {
            return;
        }
        std::thread::sleep(WAIT_SLEEP);
    }
    panic!("no log containing {needle}");
}

pub struct Setup {
    pub rt: Runtime,
    pub llm: QueueLlm,
    pub ui: RecordingUi,
    pub clock: FakeClock,
    pub notifier: FakeNotifier,
    pub light: FakeLight,
    _dir: TempDir,
}

pub fn setup() -> Setup {
    let dir = TempDir::new().unwrap();
    let clock = FakeClock::at(START, 0);
    let scheduler = Scheduler::new(dir.path().join("jobs.json"), Arc::new(clock.clone()));
    let store = WatchStore::new(dir.path().join("watches.json"));
    let light = FakeLight::page(CHEAP_PAGE);
    let checker = WatchChecker::new(Arc::new(light.clone()), None);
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
        light,
        _dir: dir,
    }
}
