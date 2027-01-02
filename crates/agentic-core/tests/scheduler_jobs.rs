#[path = "support/fake_clock.rs"]
mod fake_clock;

use std::sync::Arc;

use agentic_core::scheduler::{
    ClockPort, EMPTY_PROMPT_ERROR, FixedOffsetClock, SCHEDULE_FORMAT_ERROR, Schedule, Scheduler,
    UtcClock, WorkflowEdge, WorkflowStep, parse_schedule,
};
use fake_clock::FakeClock;
use tempfile::TempDir;

const HOUR: u64 = 3_600;
const LOCAL_MIDNIGHT: u64 = 20_000 * 86_400;
const JAKARTA_OFFSET: i64 = 7 * 3_600;

fn scheduler(dir: &TempDir, clock: &FakeClock) -> Scheduler {
    Scheduler::new(
        dir.path().join("agent_schedules.json"),
        Arc::new(clock.clone()),
    )
}

fn local(hours: u64) -> u64 {
    LOCAL_MIDNIGHT + hours * HOUR - JAKARTA_OFFSET as u64
}

#[test]
fn expressions_parse_intervals_and_validate_daily_times() {
    assert_eq!(parse_schedule("every:15m"), Ok(Schedule::Every(900)));
    assert_eq!(parse_schedule(" EVERY:2h "), Ok(Schedule::Every(7_200)));
    assert_eq!(parse_schedule("every:3s"), Ok(Schedule::Every(10)));
    assert_eq!(
        parse_schedule("daily:09:30"),
        Ok(Schedule::Daily {
            hour: 9,
            minute: 30
        })
    );
    assert_eq!(
        parse_schedule("invalid"),
        Err(SCHEDULE_FORMAT_ERROR.to_string())
    );
    assert!(parse_schedule("every:xm").unwrap_err().contains("every:Nm"));
    assert!(
        parse_schedule("daily:24:00")
            .unwrap_err()
            .contains("00:00 to 23:59")
    );
    assert!(parse_schedule("daily:9").is_err());
}

#[test]
fn jobs_are_added_popped_when_due_and_removed() {
    let dir = TempDir::new().unwrap();
    let clock = FakeClock::at(1_000, 0);
    let jobs = scheduler(&dir, &clock);
    let job = jobs.add("every:10m", "Cek berita Rust").unwrap();
    assert_eq!((job.id.as_str(), job.next_run_at), ("job-1", 1_600));
    clock.set(1_500);
    assert!(jobs.pop_due().is_none());
    clock.set(1_600);
    let due = jobs.pop_due().expect("due");
    assert_eq!(
        (due.id.as_str(), due.last_run_at, due.next_run_at),
        ("job-1", 1_600, 2_200)
    );
    clock.set(1_601);
    assert!(jobs.pop_due().is_none());
    assert!(jobs.remove("job-1"));
    assert!(!jobs.remove("job-1"));
    assert!(jobs.list().is_empty());
    assert_eq!(jobs.add("every:1h", "  ").unwrap_err(), EMPTY_PROMPT_ERROR);
}

#[test]
fn daily_jobs_fire_at_the_local_wall_clock_time() {
    let dir = TempDir::new().unwrap();
    let clock = FakeClock::at(local(8), JAKARTA_OFFSET);
    let jobs = scheduler(&dir, &clock);
    let morning = jobs.add("daily:09:00", "Ringkas email").unwrap();
    assert_eq!(morning.next_run_at, local(9));
    clock.set(local(9) - 1);
    assert!(jobs.pop_due().is_none());
    clock.set(local(9) + 30);
    let due = jobs.pop_due().expect("09:00 job");
    assert_eq!(due.next_run_at, local(24 + 9));
    clock.set(local(10));
    let late = jobs.add("daily:09:00", "Besok pagi").unwrap();
    assert_eq!(late.next_run_at, local(24 + 9));
}

#[test]
fn job_ids_stay_unique_after_removal() {
    let dir = TempDir::new().unwrap();
    let clock = FakeClock::at(1_000, 0);
    let jobs = scheduler(&dir, &clock);
    jobs.add("every:1h", "a").unwrap();
    jobs.add("every:1h", "b").unwrap();
    assert!(jobs.remove("job-1"));
    let third = jobs.add("every:1h", "c").unwrap();
    assert_eq!(third.id, "job-3");
    let ids: Vec<String> = jobs.list().into_iter().map(|job| job.id).collect();
    assert_eq!(ids, ["job-2", "job-3"]);
}

#[test]
fn daily_schedule_is_due_at_local_hour_and_not_at_utc_hour() {
    let dir = TempDir::new().unwrap();
    let utc_nine = LOCAL_MIDNIGHT + 9 * HOUR;
    let clock = FakeClock::at(local(8), JAKARTA_OFFSET);
    let jobs = scheduler(&dir, &clock);
    jobs.add("daily:09:00", "Morning brief").unwrap();
    clock.set(utc_nine - JAKARTA_OFFSET as u64 - 1);
    assert!(jobs.pop_due().is_none());
    clock.set(local(9));
    assert!(jobs.pop_due().is_some());
}

#[test]
fn fixed_offset_clock_reports_its_offset() {
    let clock = FixedOffsetClock::new(JAKARTA_OFFSET);
    assert_eq!(clock.utc_offset_secs(), JAKARTA_OFFSET);
    assert_eq!(UtcClock.utc_offset_secs(), 0);
}

#[test]
fn weekly_expressions_parse_and_roll_across_days_and_times() {
    let parsed = parse_schedule("weekly:mon,wed,fri@17:00,09:00").unwrap();
    assert_eq!(
        parsed,
        Schedule::Weekly {
            days: 0b001_0101,
            times: vec![(9, 0), (17, 0)]
        }
    );
    let alias = parse_schedule("days:sen,rab,jum@09:00").unwrap();
    assert_eq!(
        alias,
        Schedule::Weekly {
            days: 0b001_0101,
            times: vec![(9, 0)]
        }
    );
    assert!(parse_schedule("weekly:mon").is_err());
    assert!(parse_schedule("weekly:xyz@09:00").is_err());

    let dir = TempDir::new().unwrap();
    let clock = FakeClock::at(local(8), JAKARTA_OFFSET);
    let jobs = scheduler(&dir, &clock);
    let job = jobs
        .add("weekly:mon,wed,fri@09:00,17:00", "Check portal")
        .unwrap();
    assert_eq!(job.next_run_at, local(9));
    clock.set(local(9));
    let due1 = jobs.pop_due().unwrap();
    assert_eq!(due1.next_run_at, local(17));
    clock.set(local(17));
    let due2 = jobs.pop_due().unwrap();
    assert_eq!(due2.next_run_at, local(72 + 9));
}

#[test]
fn workflow_jobs_persist_update_and_compile_ordered_steps() {
    let dir = TempDir::new().unwrap();
    let clock = FakeClock::at(local(8), JAKARTA_OFFSET);
    let jobs = scheduler(&dir, &clock);
    let steps = vec![
        WorkflowStep {
            id: "n1".into(),
            action: "open_url".into(),
            label: "Open Portal".into(),
            target: "https://portal.example.com".into(),
            ..Default::default()
        },
        WorkflowStep {
            id: "n2".into(),
            action: "condition".into(),
            label: "Logged in?".into(),
            target: "Dashboard visible".into(),
            ..Default::default()
        },
        WorkflowStep {
            id: "n3".into(),
            action: "sso_login".into(),
            label: "SSO Login".into(),
            target: "Sign in with SSO".into(),
            value: "reuse-session".into(),
            note: "Ask user if OTP appears".into(),
            ..Default::default()
        },
        WorkflowStep {
            id: "n4".into(),
            action: "fill".into(),
            label: "Fill Reason".into(),
            target: "Reason".into(),
            value: "Daily check-in".into(),
            ..Default::default()
        },
    ];
    let edges = vec![
        WorkflowEdge { id: "e1".into(), from: "n1".into(), to: "n2".into(), branch: "next".into() },
        WorkflowEdge { id: "e2".into(), from: "n2".into(), to: "n4".into(), branch: "true".into() },
        WorkflowEdge { id: "e3".into(), from: "n2".into(), to: "n3".into(), branch: "false".into() },
        WorkflowEdge { id: "e4".into(), from: "n3".into(), to: "n4".into(), branch: "next".into() },
    ];
    let created = jobs
        .add_with_workflow(
            "weekly:weekdays@08:30",
            "Daily SSO Form",
            "https://portal.example.com",
            "",
            steps,
            edges,
        )
        .unwrap();
    assert_eq!(created.workflow.len(), 4);
    assert_eq!(created.edges.len(), 4);
    let compiled = created.compile_agent_prompt();
    assert!(compiled.contains("Daily SSO Form"));
    assert!(compiled.contains("if TRUE -> [n4: Fill Reason]"));
    assert!(compiled.contains("if FALSE -> [n3: SSO Login]"));
    assert!(compiled.contains("[SSO Login]"));
    assert!(compiled.contains("Reuse existing signed-in browser sessions"));
    assert!(compiled.contains("[WF:<nodeId>:running]"));
    assert!(compiled.contains("[Fill field] | label: Fill Reason | target: Reason | value: Daily check-in"));

    let updated = jobs
        .update_job(
            &created.id,
            "daily:07:45",
            "Updated SSO Form",
            "https://portal.example.com/form",
            "Confirm receipt message.",
            created.workflow.clone(),
            created.edges.clone(),
        )
        .unwrap();
    assert_eq!(updated.name, "Updated SSO Form");
    assert_eq!(updated.expr, "daily:07:45");
    assert_eq!(updated.edges.len(), 4);
    assert!(updated.compile_agent_prompt().contains("Confirm receipt message."));
}
