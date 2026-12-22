use agentic_core::delegate::{CardRef, WORKER_FAILED_MARKER};
use agentic_core::goals::{
    CardVerdict, Column, GoalBoard, GoalStatus, GoalStore, UNKNOWN_CARD_ERROR, UNKNOWN_GOAL_ERROR,
    WORKER_FAILED_REASON, apply_card_report, card_verdict,
};
use tempfile::tempdir;

const NOW: u64 = 1_000;
const HEADER: &str = "[Worker report | Role: researcher]";
const DONE_BODY: &str = r#"{"completed": true, "summary": "All good"}"#;
const BLOCKED_BODY: &str =
    r#"{"completed": false, "summary": "Stuck", "blocked_reason": "Login wall"}"#;
const BLOCKED_NO_REASON_BODY: &str = r#"{"completed": false, "summary": "Stuck here"}"#;
const FAILURE_ERROR: &str = "model timed out";

struct Fixture {
    _dir: tempfile::TempDir,
    board: GoalBoard,
    card: CardRef,
}

fn fixture() -> Fixture {
    let dir = tempdir().unwrap();
    let board = GoalBoard::new(GoalStore::new(dir.path().join("goals.json")));
    let goal = board.store().create_goal("Goal", "Desc", NOW).unwrap();
    let added = board
        .store()
        .add_card(&goal.id, "Card", "Do the thing", NOW)
        .unwrap();
    let card = CardRef {
        goal_id: goal.id.clone(),
        card_id: added.id,
    };
    Fixture {
        _dir: dir,
        board,
        card,
    }
}

fn report(body: &str) -> String {
    format!("{HEADER}\n{body}")
}

fn failure_report(error: &str) -> String {
    format!("{WORKER_FAILED_MARKER} | Role: researcher]: {error}")
}

fn column_of(fx: &Fixture) -> Column {
    let goal = fx.board.store().get(&fx.card.goal_id).unwrap();
    goal.cards[0].column
}

#[test]
fn completed_report_is_done() {
    assert_eq!(card_verdict(&report(DONE_BODY)), CardVerdict::Done);
}

#[test]
fn unparseable_report_is_done() {
    assert_eq!(card_verdict(&report("plain prose")), CardVerdict::Done);
}

#[test]
fn incomplete_report_is_blocked_with_its_reason() {
    assert_eq!(
        card_verdict(&report(BLOCKED_BODY)),
        CardVerdict::Blocked("Login wall".to_string())
    );
}

#[test]
fn incomplete_report_without_reason_falls_back_to_summary() {
    assert_eq!(
        card_verdict(&report(BLOCKED_NO_REASON_BODY)),
        CardVerdict::Blocked("Stuck here".to_string())
    );
}

#[test]
fn failed_worker_is_blocked_with_the_error() {
    assert_eq!(
        card_verdict(&failure_report(FAILURE_ERROR)),
        CardVerdict::Blocked(FAILURE_ERROR.to_string())
    );
    assert_eq!(
        card_verdict(WORKER_FAILED_MARKER),
        CardVerdict::Blocked(WORKER_FAILED_REASON.to_string())
    );
}

#[test]
fn done_report_moves_card_to_done_and_completes_goal() {
    let fx = fixture();
    let goal = apply_card_report(fx.board.store(), &fx.card, &report(DONE_BODY), NOW).unwrap();
    assert_eq!(column_of(&fx), Column::Done);
    assert_eq!(goal.status, GoalStatus::Completed);
}

#[test]
fn blocked_report_moves_card_to_blocked() {
    let fx = fixture();
    apply_card_report(fx.board.store(), &fx.card, &report(BLOCKED_BODY), NOW).unwrap();
    assert_eq!(column_of(&fx), Column::Blocked);
}

#[test]
fn failed_worker_moves_card_to_blocked() {
    let fx = fixture();
    apply_card_report(
        fx.board.store(),
        &fx.card,
        &failure_report(FAILURE_ERROR),
        NOW,
    )
    .unwrap();
    assert_eq!(column_of(&fx), Column::Blocked);
}

#[test]
fn report_for_a_missing_card_is_an_error() {
    let fx = fixture();
    let missing = CardRef {
        goal_id: fx.card.goal_id.clone(),
        card_id: "missing".to_string(),
    };
    let error = apply_card_report(fx.board.store(), &missing, &report(DONE_BODY), NOW).unwrap_err();
    assert_eq!(error, UNKNOWN_CARD_ERROR);
}

#[test]
fn prepare_delegation_moves_card_to_doing_and_links_it() {
    let fx = fixture();
    let brief = fx
        .board
        .prepare_delegation(&fx.card.goal_id, &fx.card.card_id, NOW)
        .unwrap();
    assert_eq!(column_of(&fx), Column::Doing);
    let linked = brief.card.unwrap();
    assert_eq!(linked.goal_id, fx.card.goal_id);
    assert_eq!(linked.card_id, fx.card.card_id);
}

#[test]
fn prepare_delegation_rejects_unknown_goal_and_card() {
    let fx = fixture();
    let goal_error = fx
        .board
        .prepare_delegation("missing", &fx.card.card_id, NOW)
        .unwrap_err();
    assert_eq!(goal_error, UNKNOWN_GOAL_ERROR);
    let card_error = fx
        .board
        .prepare_delegation(&fx.card.goal_id, "missing", NOW)
        .unwrap_err();
    assert_eq!(card_error, UNKNOWN_CARD_ERROR);
}
