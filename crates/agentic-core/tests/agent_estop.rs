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

use agentic_core::agent::{AgentRuntime, ESTOP_UNAVAILABLE, RunOrigin};
use agentic_core::estop::EmergencyStop;
use agentic_core::scheduler::Scheduler;
use fake_clock::FakeClock;
use recording_ui::RecordingUi;
use replies::text_reply;
use stub_ports::{PageStub, QueueLlm, Runtime};
use tempfile::TempDir;

const START: u64 = 1_000;
const STEP: Duration = Duration::from_secs(2);
const PAUSED_LINE: &str = "🛑 Tombol darurat aktif — jadwal ditahan sampai dilepas.";

struct Fixture {
    dir: TempDir,
    clock: FakeClock,
    rt: Runtime,
    ui: RecordingUi,
    llm: QueueLlm,
}

fn fixture(with_scheduler_estop: bool) -> Fixture {
    let dir = TempDir::new().unwrap();
    let clock = FakeClock::at(START, 0);
    let stop = EmergencyStop::in_dir(dir.path());
    let mut scheduler = Scheduler::new(dir.path().join("jobs.json"), Arc::new(clock.clone()));
    if with_scheduler_estop {
        scheduler = scheduler.with_estop(stop.clone());
    }
    let (ui, llm) = (RecordingUi::default(), QueueLlm::default());
    let (_sender, receiver) = channel();
    let rt = AgentRuntime::new(PageStub, llm.clone(), ui.clone(), receiver)
        .with_scheduler(scheduler)
        .with_estop(stop);
    Fixture {
        dir,
        clock,
        rt,
        ui,
        llm,
    }
}

fn jobs(fixture: &Fixture) -> Scheduler {
    Scheduler::new(
        fixture.dir.path().join("jobs.json"),
        Arc::new(fixture.clock.clone()),
    )
}

#[test]
fn scheduled_jobs_do_not_start_while_the_marker_exists() {
    let mut f = fixture(false);
    jobs(&f).add("every:1m", "ringkas berita").unwrap();
    f.rt.engage_estop("uji").unwrap();
    let start = Instant::now();
    f.clock.set(START + 120);
    f.rt.tick(start);
    f.rt.tick(start + STEP);
    assert!(!f.rt.state.running);
    let paused = f.ui.lines().iter().filter(|l| *l == PAUSED_LINE).count();
    assert_eq!(paused, 1, "the pause is reported once");
    assert_eq!(jobs(&f).list()[0].last_run_at, 0, "the job stays queued");

    f.rt.release_estop().unwrap();
    f.llm.0.lock().unwrap().push_back(text_reply("selesai"));
    f.clock.set(START + 150);
    f.rt.tick(start + STEP * 2);
    assert!(f.rt.state.running);
    assert_eq!(f.rt.state.task, "ringkas berita");
}

#[test]
fn scheduler_level_gate_also_holds_jobs() {
    let mut f = fixture(true);
    jobs(&f).add("every:1m", "x").unwrap();
    f.rt.engage_estop("uji").unwrap();
    f.clock.set(START + 120);
    f.rt.tick(Instant::now());
    assert!(!f.rt.state.running);
    assert_eq!(jobs(&f).list()[0].last_run_at, 0);
}

#[test]
fn engaging_stops_the_current_run_and_blocks_unattended_starts() {
    let mut f = fixture(false);
    let now = Instant::now();
    f.rt.start("", "kerja", now);
    assert!(f.rt.state.running);
    f.rt.engage_estop("darurat").unwrap();
    assert!(!f.rt.state.running);
    assert!(f.rt.estop_engaged());
    assert_eq!(
        f.rt.estop_state().unwrap().reason.as_deref(),
        Some("darurat")
    );
    assert!(f.rt.hydrate_payload()["estop"].as_bool().unwrap());

    f.rt.start_as(RunOrigin::Gateway, "", "dari gateway", now);
    assert!(!f.rt.state.running);
    f.rt.start_as(RunOrigin::Scheduled, "", "terjadwal", now);
    assert!(!f.rt.state.running);
    f.rt.start_as(RunOrigin::Interactive, "", "dari pengguna", now);
    assert!(f.rt.state.running);

    f.rt.release_estop().unwrap();
    assert!(!f.rt.estop_engaged());
    assert!(!f.rt.hydrate_payload()["estop"].as_bool().unwrap());
}

#[test]
fn estop_needs_a_configured_marker() {
    let (_sender, receiver) = channel();
    let mut rt = AgentRuntime::new(
        PageStub,
        QueueLlm::default(),
        RecordingUi::default(),
        receiver,
    );
    assert_eq!(rt.engage_estop("x"), Err(ESTOP_UNAVAILABLE.to_string()));
    assert!(!rt.estop_engaged());
}
