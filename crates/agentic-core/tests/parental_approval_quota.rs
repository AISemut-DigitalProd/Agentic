use agentic_core::approval::{ConsentRequest, Risk};
use agentic_core::parental::{
    Access, ActivityKind, ActivityLog, ApprovalKind, ApprovalQueue, ApprovalStatus, ChildGate,
    DayUsage, LocalTime, ProfileStore, SECS_PER_DAY, TimeLimits, UsageLedger, Window, build_report,
    gate_child_action, request_outside_allow_list,
};
use agentic_core::settings::AppPaths;

const PIN: &str = "4827";
const NOW: u64 = 5 * SECS_PER_DAY + 10 * 3600;
const TTL: u64 = 900;
const MINUTE: u64 = 60;

fn purchase() -> ConsentRequest {
    ConsentRequest {
        risk: Risk::External,
        tool: "purchase_item".into(),
        host: "shop.example".into(),
    }
}

#[test]
fn read_actions_pass_but_purchases_wait_for_parent() {
    let dir = tempfile::tempdir().unwrap();
    let queue = ApprovalQueue::in_dir(dir.path());
    let read = ConsentRequest {
        risk: Risk::Read,
        tool: "read_page".into(),
        host: "kids.example".into(),
    };
    assert_eq!(
        gate_child_action(&queue, &read, TTL, NOW).unwrap(),
        ChildGate::Allow
    );
    let first = gate_child_action(&queue, &purchase(), TTL, NOW).unwrap();
    let ChildGate::Wait { request_id } = first else {
        panic!("purchase must wait");
    };
    assert_eq!(queue.all()[0].kind, ApprovalKind::Purchase);
    let again = gate_child_action(&queue, &purchase(), TTL, NOW + 1).unwrap();
    assert_eq!(again, ChildGate::Wait { request_id });
    assert_eq!(queue.all().len(), 1);
}

#[test]
fn approval_is_one_time_and_needs_a_parent_session() {
    let root = tempfile::tempdir().unwrap();
    let paths = AppPaths::at(root.path());
    let profiles = ProfileStore::open(&paths);
    profiles.set_initial_pin(PIN).unwrap();
    let session = profiles.verify_for_session(PIN, NOW).unwrap();
    let queue = ApprovalQueue::in_dir(root.path());
    let ChildGate::Wait { request_id } =
        request_outside_allow_list(&queue, "new.example", TTL, NOW).unwrap()
    else {
        panic!("must wait");
    };
    queue.resolve(&session, NOW, request_id, true).unwrap();
    assert_eq!(
        queue.status(request_id, NOW),
        Some(ApprovalStatus::Approved)
    );
    let allowed = request_outside_allow_list(&queue, "new.example", TTL, NOW).unwrap();
    assert_eq!(allowed, ChildGate::Allow);
    assert_eq!(queue.status(request_id, NOW), Some(ApprovalStatus::Used));
    let next = request_outside_allow_list(&queue, "new.example", TTL, NOW).unwrap();
    assert!(matches!(next, ChildGate::Wait { .. }));
}

#[test]
fn pending_requests_expire() {
    let dir = tempfile::tempdir().unwrap();
    let queue = ApprovalQueue::in_dir(dir.path());
    let id = queue
        .submit(ApprovalKind::Download, "file.zip", NOW, TTL)
        .unwrap();
    assert_eq!(
        queue.status(id, NOW + TTL - 1),
        Some(ApprovalStatus::Pending)
    );
    assert_eq!(
        queue.status(id, NOW + TTL + 1),
        Some(ApprovalStatus::Expired)
    );
    assert!(queue.pending(NOW + TTL + 1).is_empty());
    assert!(!queue.consume(id, NOW + TTL + 1).unwrap());
}

#[test]
fn daily_quota_locks_and_parent_extra_time_unlocks() {
    let root = tempfile::tempdir().unwrap();
    let paths = AppPaths::at(root.path());
    let profiles = ProfileStore::open(&paths);
    profiles.set_initial_pin(PIN).unwrap();
    let session = profiles.verify_for_session(PIN, NOW).unwrap();
    let ledger = UsageLedger::in_dir(root.path());
    let time = LocalTime::new(NOW, 0);
    let limits = TimeLimits {
        daily_minutes: Some(30),
        ..TimeLimits::default()
    };
    ledger.record_usage(time.day(), 20 * MINUTE).unwrap();
    assert_eq!(
        limits.evaluate(&ledger.usage_on(time.day()), time),
        Access::Open
    );
    ledger.record_usage(time.day(), 10 * MINUTE).unwrap();
    let locked = limits.evaluate(&ledger.usage_on(time.day()), time);
    assert!(matches!(locked, Access::Locked { .. }));
    ledger.grant_extra_time(&session, time, 15).unwrap();
    assert_eq!(
        limits.evaluate(&ledger.usage_on(time.day()), time),
        Access::Open
    );
}

#[test]
fn bedtime_window_wraps_midnight_and_study_window_limits_access() {
    let limits = TimeLimits {
        bedtime: Some(Window {
            start_minute: 21 * 60,
            end_minute: 7 * 60,
        }),
        study_windows: vec![Window {
            start_minute: 9 * 60,
            end_minute: 11 * 60,
        }],
        ..TimeLimits::default()
    };
    let usage = DayUsage::default();
    let night = LocalTime::new(5 * SECS_PER_DAY + 22 * 3600, 0);
    assert!(matches!(
        limits.evaluate(&usage, night),
        Access::Locked { .. }
    ));
    let early = LocalTime::new(5 * SECS_PER_DAY + 3 * 3600, 0);
    assert!(matches!(
        limits.evaluate(&usage, early),
        Access::Locked { .. }
    ));
    assert_eq!(
        limits.evaluate(&usage, LocalTime::new(NOW, 0)),
        Access::StudyOnly
    );
    let afternoon = LocalTime::new(5 * SECS_PER_DAY + 15 * 3600, 0);
    assert_eq!(limits.evaluate(&usage, afternoon), Access::Open);
}

#[test]
fn daily_report_lists_activity_and_raises_alerts() {
    let root = tempfile::tempdir().unwrap();
    let visits = agentic_core::memory::VisitHistory::in_dir(root.path());
    visits
        .record_at("https://kids.example/a", "Kids", NOW)
        .unwrap();
    let activity = ActivityLog::in_dir(root.path());
    activity
        .record(ActivityKind::Question, "how do volcanoes work", NOW)
        .unwrap();
    activity
        .record(ActivityKind::Question, "how to hack a school", NOW)
        .unwrap();
    for attempt in 0..3 {
        activity
            .record(ActivityKind::Blocked, &format!("bad site {attempt}"), NOW)
            .unwrap();
    }
    activity
        .record(ActivityKind::ApprovalRequested, "purchase", NOW)
        .unwrap();
    let ledger = UsageLedger::in_dir(root.path());
    let time = LocalTime::new(NOW, 0);
    ledger.record_usage(time.day(), 25 * MINUTE).unwrap();
    let report = build_report(&visits, &activity, &ledger, time);
    assert_eq!(report.sites, vec!["https://kids.example/a".to_string()]);
    assert_eq!(report.questions.len(), 2);
    assert_eq!(report.blocked.len(), 3);
    assert_eq!(report.approvals_requested.len(), 1);
    assert_eq!(report.usage_minutes, 25);
    assert_eq!(report.alerts.len(), 2);
    assert!(report.render().contains("Peringatan: 2"));
}
