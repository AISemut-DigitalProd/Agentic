use agentic_core::approval::{Risk, consent_spec};
use agentic_core::goals::{
    GoalBoard, GoalStore, REPLAY_UNAVAILABLE_ERROR, UNKNOWN_COLUMN_ERROR, UNKNOWN_OP_ERROR,
};
use agentic_core::tools::agent_tools;
use serde_json::{Value, json};
use tempfile::tempdir;

const NOW: u64 = 1_000;
const TOOL: &str = "goal_board";

fn board() -> (tempfile::TempDir, GoalBoard) {
    let dir = tempdir().unwrap();
    let board = GoalBoard::new(GoalStore::new(dir.path().join("goals.json")));
    (dir, board)
}

fn parse(text: &str) -> Value {
    serde_json::from_str(text).unwrap()
}

#[test]
fn schema_exposes_the_goal_board_tool() {
    let found = agent_tools()
        .iter()
        .any(|tool| tool["function"]["name"] == TOOL);
    assert!(found);
}

#[test]
fn create_add_move_and_list_round_trip() {
    let (_dir, board) = board();
    let created = parse(
        &board
            .apply(
                &json!({"op": "create", "title": "Launch", "description": "d"}),
                NOW,
            )
            .unwrap(),
    );
    let goal_id = created["id"].as_str().unwrap().to_string();
    let with_card = parse(
        &board
            .apply(
                &json!({"op": "add_card", "goal_id": goal_id, "title": "Task", "detail": "x"}),
                NOW,
            )
            .unwrap(),
    );
    let card_id = with_card["id"].as_str().unwrap().to_string();
    let moved = parse(
        &board
            .apply(
                &json!({"op": "move_card", "goal_id": goal_id, "card_id": card_id, "column": "done"}),
                NOW,
            )
            .unwrap(),
    );
    assert_eq!(moved["status"], "completed");
    let listed = parse(&board.apply(&json!({"op": "list"}), NOW).unwrap());
    assert_eq!(listed.as_array().unwrap().len(), 1);
}

#[test]
fn bad_inputs_are_reported() {
    let (_dir, board) = board();
    assert_eq!(
        board.apply(&json!({"op": "nope"}), NOW).unwrap_err(),
        UNKNOWN_OP_ERROR
    );
    assert_eq!(
        board
            .apply(&json!({"op": "move_card", "column": "sideways"}), NOW)
            .unwrap_err(),
        UNKNOWN_COLUMN_ERROR
    );
}

#[test]
fn link_evidence_needs_a_replay_store() {
    let (_dir, board) = board();
    let error = board
        .apply(
            &json!({"op": "link_evidence", "goal_id": "g", "card_id": "c", "run_id": "r"}),
            NOW,
        )
        .unwrap_err();
    assert_eq!(error, REPLAY_UNAVAILABLE_ERROR);
}

#[test]
fn changing_ops_need_consent_and_list_does_not() {
    let create = consent_spec(TOOL, &json!({"op": "create"})).unwrap();
    assert_eq!(create.risk, Risk::Write);
    assert_eq!(create.tool, "agent.goals");
    assert!(consent_spec(TOOL, &json!({"op": "list"})).is_none());
}
