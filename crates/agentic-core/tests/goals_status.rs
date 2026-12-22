use agentic_core::goals::{Column, GoalStatus, GoalStore};
use tempfile::tempdir;

const NOW: u64 = 1_000;
const TITLE: &str = "Ship release";
const DESCRIPTION: &str = "Everything for v1";
const CARD_TITLE: &str = "Write notes";
const DETAIL: &str = "Draft the changelog";

fn store() -> (tempfile::TempDir, GoalStore) {
    let dir = tempdir().unwrap();
    let store = GoalStore::new(dir.path().join("goals.json"));
    (dir, store)
}

#[test]
fn new_goal_is_active() {
    let (_dir, store) = store();
    let goal = store.create_goal(TITLE, DESCRIPTION, NOW).unwrap();
    assert_eq!(goal.status, GoalStatus::Active);
}

#[test]
fn finishing_every_card_completes_the_goal() {
    let (_dir, store) = store();
    let goal = store.create_goal(TITLE, DESCRIPTION, NOW).unwrap();
    let card_id = store
        .add_card(&goal.id, CARD_TITLE, DETAIL, NOW)
        .unwrap()
        .id;
    let goal = store
        .move_card(&goal.id, &card_id, Column::Done, NOW)
        .unwrap();
    assert_eq!(goal.status, GoalStatus::Completed);
    assert_eq!(store.get(&goal.id).unwrap().status, GoalStatus::Completed);
}

#[test]
fn blocked_card_keeps_goal_active() {
    let (_dir, store) = store();
    let goal = store.create_goal(TITLE, DESCRIPTION, NOW).unwrap();
    let card_id = store
        .add_card(&goal.id, CARD_TITLE, DETAIL, NOW)
        .unwrap()
        .id;
    let goal = store
        .move_card(&goal.id, &card_id, Column::Blocked, NOW)
        .unwrap();
    assert_eq!(goal.status, GoalStatus::Active);
}

#[test]
fn new_card_reactivates_a_completed_goal() {
    let (_dir, store) = store();
    let goal = store.create_goal(TITLE, DESCRIPTION, NOW).unwrap();
    let card_id = store
        .add_card(&goal.id, CARD_TITLE, DETAIL, NOW)
        .unwrap()
        .id;
    store
        .move_card(&goal.id, &card_id, Column::Done, NOW)
        .unwrap();
    store.add_card(&goal.id, "Follow up", DETAIL, NOW).unwrap();
    let goal = store.get(&goal.id).unwrap();
    assert_eq!(goal.status, GoalStatus::Active);
}

#[test]
fn archived_status_is_sticky() {
    let (_dir, store) = store();
    let goal = store.create_goal(TITLE, DESCRIPTION, NOW).unwrap();
    store
        .set_status(&goal.id, GoalStatus::Archived, NOW)
        .unwrap();
    store.add_card(&goal.id, CARD_TITLE, DETAIL, NOW).unwrap();
    let goal = store.get(&goal.id).unwrap();
    assert_eq!(goal.status, GoalStatus::Archived);
    assert_eq!(goal.derived_status(), GoalStatus::Archived);
}
