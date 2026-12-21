#[path = "support/fake_clock.rs"]
mod fake_clock;
#[path = "support/recording_ui.rs"]
mod recording_ui;
#[path = "support/replies.rs"]
mod replies;
#[path = "support/stub_ports.rs"]
mod stub_ports;

use std::sync::Arc;
use std::sync::mpsc::channel;
use std::time::{Duration, Instant};

use agentic_core::agent::{AgentRuntime, NO_SCHEDULES, SCHEDULER_UNAVAILABLE};
use agentic_core::approval::Approvals;
use agentic_core::scheduler::Scheduler;
use fake_clock::FakeClock;
use recording_ui::RecordingUi;
use replies::{reply_with_call, text_reply};
use serde_json::json;
use stub_ports::{PageStub, QueueLlm, Runtime, tool_contents};
use tempfile::TempDir;

const TICKS: u32 = 12;
const STEP: Duration = Duration::from_secs(2);
const START: u64 = 1_000;

fn runtime(dir: &TempDir, clock: &FakeClock) -> (Runtime, QueueLlm, RecordingUi) {
    let (ui, llm) = (RecordingUi::default(), QueueLlm::default());
    let (_sender, receiver) = channel();
    let scheduler = Scheduler::new(dir.path().join("jobs.json"), Arc::new(clock.clone()));
    let rt = AgentRuntime::new(PageStub, llm.clone(), ui.clone(), receiver)
        .with_approvals(Approvals {
            auto_allow: true,
            ..Approvals::default()
        })
        .with_scheduler(scheduler);
    (rt, llm, ui)
}

fn drive(rt: &mut Runtime, start: Instant) {
    for tick in 0..TICKS {
        rt.tick(start + STEP * tick);
    }
}

#[test]
fn schedule_tool_adds_lists_and_removes_jobs() {
    let dir = TempDir::new().unwrap();
    let clock = FakeClock::at(START, 0);
    let (mut rt, llm, ui) = runtime(&dir, &clock);
    llm.0.lock().unwrap().extend([
        reply_with_call("schedule", json!({"op": "list"})),
        reply_with_call(
            "schedule",
            json!({"op": "add", "expr": "every:30m", "prompt": "cek harga"}),
        ),
        reply_with_call("schedule", json!({"op": "list"})),
        reply_with_call("schedule", json!({"op": "remove", "id": "job-1"})),
        reply_with_call(
            "schedule",
            json!({"op": "add", "expr": "hourly", "prompt": "x"}),
        ),
        text_reply("selesai"),
    ]);
    let start = Instant::now();
    rt.start("SYS", "jadwalkan", start);
    drive(&mut rt, start);
    let contents = tool_contents(&rt);
    assert_eq!(contents[0], NO_SCHEDULES);
    assert_eq!(contents[1], "Schedule job-1 created (every:30m): cek harga");
    assert_eq!(contents[2], "[job-1] every:30m — cek harga");
    assert_eq!(contents[3], "Schedule job-1 removed.");
    assert!(contents[4].starts_with("Failed to create schedule: Use a schedule like"));
    assert!(ui.lines().contains(&"⏰ schedule(add)".to_string()));
}

#[test]
fn due_jobs_start_a_run_only_when_idle_and_at_most_every_fifteen_seconds() {
    let dir = TempDir::new().unwrap();
    let clock = FakeClock::at(START, 0);
    let (mut rt, llm, ui) = runtime(&dir, &clock);
    let jobs = Scheduler::new(dir.path().join("jobs.json"), Arc::new(clock.clone()));
    jobs.add("every:1m", "ringkas berita").unwrap();
    let start = Instant::now();
    clock.set(START + 50);
    rt.tick(start);
    assert!(!rt.state.running);
    clock.set(START + 60);
    rt.tick(start + STEP);
    assert!(!rt.state.running, "throttled within 15 s of the last check");
    clock.set(START + 65);
    llm.0.lock().unwrap().push_back(text_reply("selesai"));
    rt.tick(start + STEP * 2);
    assert!(rt.state.running);
    assert_eq!(rt.state.task, "ringkas berita");
    assert!(
        ui.lines()
            .contains(&"⏰ Menjalankan jadwal [job-1]: ringkas berita".to_string())
    );
    assert_eq!(jobs.list()[0].next_run_at, START + 65 + 60);
}

#[test]
fn schedule_without_a_scheduler_reports_it_is_unavailable() {
    let (ui, llm) = (RecordingUi::default(), QueueLlm::default());
    llm.0.lock().unwrap().extend([
        reply_with_call("schedule", json!({"op": "list"})),
        text_reply("ok"),
    ]);
    let (_sender, receiver) = channel();
    let mut rt = AgentRuntime::new(PageStub, llm, ui, receiver);
    let start = Instant::now();
    rt.start("SYS", "jadwal", start);
    drive(&mut rt, start);
    assert_eq!(tool_contents(&rt)[0], SCHEDULER_UNAVAILABLE);
}
