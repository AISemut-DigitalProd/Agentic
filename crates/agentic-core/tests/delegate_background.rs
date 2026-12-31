#[path = "support/fake_workers.rs"]
mod fake_workers;

use std::sync::Arc;
use std::time::Duration;

use agentic_core::delegate::{
    BACKGROUND_LIMIT_ERROR, BackgroundDelegates, BackgroundStatus, DelegateBrief, HANDLE_PREFIX,
};
use fake_workers::FakeWorkers;
use tokio::time::sleep;

fn brief() -> DelegateBrief {
    DelegateBrief {
        goal: "look".to_string(),
        role: "researcher".to_string(),
        context: String::new(),
        url: String::new(),
        worker: None,
        card: None,
    }
}

async fn settle() {
    sleep(Duration::from_millis(50)).await;
}

fn delegates(workers: &FakeWorkers) -> BackgroundDelegates {
    BackgroundDelegates::new(Arc::new(workers.clone()), tokio::runtime::Handle::current())
}

#[tokio::test]
async fn handle_is_returned_before_the_worker_finishes() {
    let workers = FakeWorkers::default();
    let background = delegates(&workers);
    let handle = background.start(brief(), Vec::new(), None).unwrap();
    assert!(handle.starts_with(HANDLE_PREFIX));
    settle().await;
    assert_eq!(workers.started_count(), 1);
    assert_eq!(background.running(), 1);
    assert!(background.take_for_new_turn(false).is_empty());
}

#[tokio::test]
async fn result_waits_for_a_new_turn() {
    let workers = FakeWorkers::default();
    let background = delegates(&workers);
    let handle = background.start(brief(), Vec::new(), None).unwrap();
    workers.release.add_permits(1);
    settle().await;
    assert!(background.take_for_new_turn(true).is_empty());
    let delivered = background.take_for_new_turn(false);
    assert_eq!(delivered.len(), 1);
    assert_eq!(delivered[0].handle, handle);
    assert!(delivered[0].turn_message().to_string().contains(&handle));
    assert!(background.take_for_new_turn(false).is_empty());
    assert_eq!(background.running(), 0);
}

#[tokio::test]
async fn at_most_two_run_at_once() {
    let workers = FakeWorkers::default();
    let background = delegates(&workers);
    background.start(brief(), Vec::new(), None).unwrap();
    background.start(brief(), Vec::new(), None).unwrap();
    let refused = background.start(brief(), Vec::new(), None).unwrap_err();
    assert_eq!(refused, BACKGROUND_LIMIT_ERROR);
    workers.release.add_permits(2);
    settle().await;
    assert!(background.start(brief(), Vec::new(), None).is_ok());
}

#[tokio::test]
async fn poll_reports_running_then_finished_then_unknown() {
    let workers = FakeWorkers::default();
    let background = delegates(&workers);
    let handle = background.start(brief(), Vec::new(), None).unwrap();
    assert_eq!(background.poll(&handle), BackgroundStatus::Running);
    workers.release.add_permits(1);
    settle().await;
    assert!(matches!(
        background.poll(&handle),
        BackgroundStatus::Finished(report) if report.contains("worker answer")
    ));
    background.take_for_new_turn(false);
    assert_eq!(background.poll(&handle), BackgroundStatus::Unknown);
}

#[tokio::test]
async fn cancel_stops_a_running_delegate_and_frees_its_slot() {
    let workers = FakeWorkers::default();
    let background = delegates(&workers);
    let handle = background.start(brief(), Vec::new(), None).unwrap();
    assert!(background.cancel(&handle));
    assert!(!background.cancel(&handle));
    assert_eq!(background.running(), 0);
    workers.release.add_permits(1);
    settle().await;
    assert!(background.take_for_new_turn(false).is_empty());
    assert_eq!(background.poll(&handle), BackgroundStatus::Unknown);
}
