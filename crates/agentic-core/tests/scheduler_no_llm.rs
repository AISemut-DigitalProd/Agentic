#[path = "support/fake_clock.rs"]
mod fake_clock;
#[path = "support/no_llm_fakes.rs"]
mod no_llm_fakes;

use std::sync::Arc;

use agentic_core::scheduler::{
    DeliveryPort, DeliveryTarget, EMPTY_OUTPUT_NOTICE, EMPTY_PAYLOAD_ERROR, JobKind,
    MISSING_LANGUAGE_ERROR, NoLlmJob, PROMPT_KIND_ERROR, PlatformDelivery, Scheduler,
    UNKNOWN_PLATFORM_ERROR,
};
use agentic_core::script_rpc::ScriptRun;
use fake_clock::FakeClock;
use no_llm_fakes::{CHAT, FakePlatform, Fakes, PLATFORM, job, ok_run, step, target};
use tempfile::TempDir;

const START: u64 = 1_000_000;

fn scheduler(dir: &TempDir, clock: &FakeClock) -> Scheduler {
    Scheduler::new(dir.path().join("jobs.json"), Arc::new(clock.clone()))
}

fn script_spec(delivery: Option<DeliveryTarget>) -> NoLlmJob {
    NoLlmJob {
        kind: JobKind::Script,
        language: "python".into(),
        payload: "print('hi')".into(),
        delivery,
    }
}

#[test]
fn old_json_without_new_fields_loads_as_prompt_job() {
    let dir = TempDir::new().unwrap();
    let raw = r#"[{"id":"job-1","expr":"every:1h","prompt":"check","enabled":true,"last_run_at":0,"next_run_at":5}]"#;
    std::fs::write(dir.path().join("jobs.json"), raw).unwrap();
    let jobs = scheduler(&dir, &FakeClock::at(START, 0)).list();
    assert_eq!(jobs[0].kind, JobKind::Prompt);
    assert_eq!(jobs[0].prompt, "check");
    assert!(jobs[0].delivery.is_none());
}

#[test]
fn add_no_llm_validates_and_persists() {
    let dir = TempDir::new().unwrap();
    let scheduler = scheduler(&dir, &FakeClock::at(START, 0));
    let prompt = NoLlmJob {
        kind: JobKind::Prompt,
        ..script_spec(None)
    };
    assert_eq!(
        scheduler.add_no_llm("every:1h", prompt),
        Err(PROMPT_KIND_ERROR.into())
    );
    let empty = NoLlmJob {
        payload: " ".into(),
        ..script_spec(None)
    };
    assert_eq!(
        scheduler.add_no_llm("every:1h", empty),
        Err(EMPTY_PAYLOAD_ERROR.into())
    );
    let no_language = NoLlmJob {
        language: String::new(),
        ..script_spec(None)
    };
    assert_eq!(
        scheduler.add_no_llm("every:1h", no_language),
        Err(MISSING_LANGUAGE_ERROR.into())
    );
    assert!(scheduler.add_no_llm("bogus", script_spec(None)).is_err());
    let added = scheduler
        .add_no_llm("every:1h", script_spec(Some(target())))
        .unwrap();
    assert_eq!(added.kind, JobKind::Script);
    assert!(added.enabled);
    assert_eq!(scheduler.list()[0].delivery, Some(target()));
}

#[test]
fn due_script_job_is_popped_with_its_payload() {
    let dir = TempDir::new().unwrap();
    let clock = FakeClock::at(START, 0);
    let scheduler = scheduler(&dir, &clock);
    scheduler.add_no_llm("every:1h", script_spec(None)).unwrap();
    assert!(scheduler.pop_due().is_none());
    clock.set(START + 3_600);
    let due = scheduler.pop_due().unwrap();
    assert_eq!(due.kind, JobKind::Script);
    assert_eq!(due.payload, "print('hi')");
}

#[test]
fn script_job_output_is_delivered_without_llm() {
    let mut fakes = Fakes::new();
    fakes.runner.run = Some(ok_run("42 rows"));
    let report = fakes.execute(&job(JobKind::Script, Some(target())));
    assert_eq!(report.output, "42 rows");
    assert!(report.delivered);
    assert_eq!(fakes.sent(), vec!["42 rows".to_string()]);
    assert_eq!(fakes.runner.seen[0].0, "python");
}

#[test]
fn script_failure_and_empty_output_are_reported_to_the_target() {
    let mut fakes = Fakes::new();
    fakes.runner.run = Some(ScriptRun {
        error: Some("boom".into()),
        ..ok_run("")
    });
    let report = fakes.execute(&job(JobKind::Script, Some(target())));
    assert_eq!(report.error.as_deref(), Some("boom"));
    assert_eq!(fakes.sent(), vec!["Job failed: boom".to_string()]);
    fakes.runner.run = Some(ok_run("  "));
    fakes.execute(&job(JobKind::Script, Some(target())));
    assert_eq!(fakes.sent()[1], EMPTY_OUTPUT_NOTICE);
}

#[test]
fn job_without_delivery_target_sends_nothing() {
    let mut fakes = Fakes::new();
    fakes.runner.run = Some(ok_run("quiet"));
    let report = fakes.execute(&job(JobKind::Script, None));
    assert!(!report.delivered);
    assert!(fakes.sent().is_empty());
}

#[test]
fn delivery_failure_is_recorded_not_fatal() {
    let mut fakes = Fakes::new();
    fakes.delivery.fail = true;
    fakes.runner.run = Some(ok_run("data"));
    let report = fakes.execute(&job(JobKind::Script, Some(target())));
    assert!(!report.delivered);
    assert_eq!(report.delivery_error.as_deref(), Some("offline"));
    assert!(report.error.is_none());
}

#[test]
fn skill_replay_never_calls_fallback_when_steps_succeed() {
    let mut fakes = Fakes::new();
    fakes.replay.steps = vec![step("open"), step("save")];
    fakes.replay.output = "saved".into();
    let report = fakes.execute(&job(JobKind::Skill, Some(target())));
    assert_eq!(fakes.replay.replayed, vec!["open", "save"]);
    assert!(fakes.fallback.recovered.is_empty());
    assert_eq!(report.fallback_steps, 0);
    assert_eq!(fakes.sent(), vec!["saved".to_string()]);
}

#[test]
fn skill_replay_calls_fallback_only_for_the_failed_step() {
    let mut fakes = Fakes::new();
    fakes.replay.steps = vec![step("open"), step("login"), step("save")];
    fakes.replay.failing = vec!["login".into()];
    fakes.replay.output = "done".into();
    let report = fakes.execute(&job(JobKind::Skill, None));
    assert_eq!(fakes.fallback.recovered, vec!["login"]);
    assert_eq!(fakes.replay.replayed, vec!["open", "login", "save"]);
    assert_eq!(report.fallback_steps, 1);
    assert!(report.error.is_none());
}

#[test]
fn unrecoverable_step_aborts_replay_and_delivers_failure() {
    let mut fakes = Fakes::new();
    fakes.replay.steps = vec![step("open"), step("login"), step("save")];
    fakes.replay.failing = vec!["login".into()];
    fakes.fallback.refuse = true;
    let report = fakes.execute(&job(JobKind::Skill, Some(target())));
    assert_eq!(fakes.replay.replayed, vec!["open", "login"]);
    assert_eq!(report.error.as_deref(), Some("llm could not recover"));
    assert_eq!(
        fakes.sent(),
        vec!["Job failed: llm could not recover".to_string()]
    );
}

#[test]
fn platform_delivery_routes_to_registered_platform() {
    let platform = Arc::new(FakePlatform::default());
    let delivery = PlatformDelivery::default().register(PLATFORM, platform.clone());
    delivery.deliver(&target(), "hello").unwrap();
    assert_eq!(
        platform.texts.lock().unwrap().front(),
        Some(&(CHAT, "hello".to_string()))
    );
    let unknown = DeliveryTarget {
        platform: "signal".into(),
        chat: CHAT,
    };
    let error = delivery.deliver(&unknown, "hello").unwrap_err();
    assert_eq!(error, format!("{UNKNOWN_PLATFORM_ERROR}signal"));
}
