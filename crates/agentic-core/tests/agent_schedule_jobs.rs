#[path = "support/fake_clock.rs"]
mod fake_clock;
#[path = "support/recording_ui.rs"]
mod recording_ui;
#[path = "support/replies.rs"]
mod replies;
#[path = "support/stub_ports.rs"]
mod stub_ports;

use std::sync::mpsc::channel;
use std::sync::{Arc, Mutex};
use std::thread::sleep;
use std::time::{Duration, Instant};

use agentic_core::agent::{AgentRuntime, RunOrigin};
use agentic_core::scheduler::{
    DeliveryTarget, JobKind, JobReport, NoLlmJob, ScheduledJob, ScheduledJobExecutor, Scheduler,
};
use fake_clock::FakeClock;
use recording_ui::RecordingUi;
use replies::text_reply;
use stub_ports::{PageStub, QueueLlm, Runtime};
use tempfile::TempDir;

const START: u64 = 1_000_000;
const HOUR: u64 = 3_600;
const POLL: Duration = Duration::from_millis(10);
const POLL_LIMIT: u32 = 300;
const STEP: Duration = Duration::from_secs(1);

#[derive(Default)]
struct FakeExecutor {
    seen: Mutex<Vec<String>>,
    report: Mutex<JobReport>,
}

impl FakeExecutor {
    fn returning(report: JobReport) -> Arc<Self> {
        Arc::new(Self {
            seen: Mutex::default(),
            report: Mutex::new(report),
        })
    }
}

impl ScheduledJobExecutor for FakeExecutor {
    fn execute(&self, job: &ScheduledJob) -> JobReport {
        self.seen.lock().unwrap().push(job.payload.clone());
        self.report.lock().unwrap().clone()
    }
}

struct Fixture {
    clock: FakeClock,
    scheduler: Scheduler,
    rt: Runtime,
    ui: RecordingUi,
    llm: QueueLlm,
    _dir: TempDir,
}

fn fixture(executor: Option<Arc<FakeExecutor>>) -> Fixture {
    let dir = TempDir::new().unwrap();
    let clock = FakeClock::at(START, 0);
    let scheduler = Scheduler::new(dir.path().join("jobs.json"), Arc::new(clock.clone()));
    let (ui, llm) = (RecordingUi::default(), QueueLlm::default());
    let (_sender, receiver) = channel();
    let mut rt = AgentRuntime::new(PageStub, llm.clone(), ui.clone(), receiver)
        .with_scheduler(scheduler.clone());
    if let Some(executor) = executor {
        rt = rt.with_job_executor(executor);
    }
    Fixture {
        clock,
        scheduler,
        rt,
        ui,
        llm,
        _dir: dir,
    }
}

fn add_job(f: &Fixture, kind: JobKind, payload: &str, delivery: Option<DeliveryTarget>) {
    let spec = NoLlmJob {
        kind,
        language: "python".into(),
        payload: payload.into(),
        delivery,
    };
    f.scheduler.add_no_llm("every:1h", spec).unwrap();
    f.clock.set(START + HOUR);
}

fn tick_until_logged(f: &mut Fixture, line: &str) {
    let start = Instant::now();
    for step in 0..POLL_LIMIT {
        f.rt.tick(start + STEP * step);
        if f.ui.lines().iter().any(|logged| logged == line) {
            return;
        }
        sleep(POLL);
    }
    panic!("never logged {line:?}, saw {:?}", f.ui.lines());
}

#[test]
fn due_script_job_runs_through_the_executor_without_the_llm() {
    let executor = FakeExecutor::returning(JobReport {
        output: "42 rows".into(),
        ..JobReport::default()
    });
    let mut f = fixture(Some(executor.clone()));
    add_job(&f, JobKind::Script, "print(42)", None);
    tick_until_logged(&mut f, "✓ Pekerjaan jadwal [job-1] selesai.");
    assert_eq!(
        *executor.seen.lock().unwrap(),
        vec!["print(42)".to_string()]
    );
    assert!(!f.rt.state.running);
    assert!(f.llm.0.lock().unwrap().is_empty());
    assert!(
        f.ui.lines()
            .contains(&"⏰ Menjalankan jadwal [job-1]: script (python): print(42)".to_string()),
        "the run log shows the script instead of an empty prompt"
    );
}

#[test]
fn failures_and_delivery_errors_are_logged_in_indonesian() {
    let executor = FakeExecutor::returning(JobReport {
        error: Some("boom".into()),
        delivery_error: Some("offline".into()),
        ..JobReport::default()
    });
    let mut f = fixture(Some(executor));
    add_job(&f, JobKind::Script, "x", None);
    tick_until_logged(&mut f, "✕ Pengiriman hasil jadwal [job-1] gagal: offline");
    assert!(
        f.ui.lines()
            .contains(&"✕ Pekerjaan jadwal [job-1] gagal: boom".to_string())
    );
}

#[test]
fn skill_job_that_needs_the_agent_starts_a_scheduled_run() {
    let executor = FakeExecutor::returning(JobReport {
        needs_agent: true,
        ..JobReport::default()
    });
    let mut f = fixture(Some(executor));
    f.llm.0.lock().unwrap().push_back(text_reply("selesai"));
    add_job(&f, JobKind::Skill, "cek-harga", None);
    tick_until_logged(
        &mut f,
        "↪ Jadwal [job-1] menjalankan skill 'cek-harga' lewat agent.",
    );
    assert!(f.rt.state.running);
    assert_eq!(f.rt.state.origin, RunOrigin::Scheduled);
    assert!(f.rt.state.task.contains("cek-harga"));
}

#[test]
fn skill_job_is_skipped_when_the_agent_is_busy() {
    let executor = FakeExecutor::returning(JobReport {
        needs_agent: true,
        ..JobReport::default()
    });
    let mut f = fixture(Some(executor));
    add_job(&f, JobKind::Skill, "cek-harga", None);
    f.rt.tick(Instant::now());
    f.rt.start("", "sedang kerja", Instant::now());
    tick_until_logged(
        &mut f,
        "⏸ Jadwal [job-1] untuk skill 'cek-harga' dilewati karena agent sedang sibuk.",
    );
    assert_eq!(f.rt.state.task, "sedang kerja");
}

#[test]
fn job_without_an_executor_is_reported_not_silently_dropped() {
    let mut f = fixture(None);
    add_job(&f, JobKind::Script, "x", None);
    f.rt.tick(Instant::now());
    assert!(
        f.ui.lines()
            .contains(&"✕ Jadwal [job-1] dilewati: pelaksana pekerjaan belum diatur.".to_string())
    );
}
