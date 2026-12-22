use agentic_core::checkpoint::unix_seconds;
use agentic_core::goals::{GoalBoard, GoalStore, OP_ADD_CARD, OP_CREATE, OP_LIST, OP_MOVE_CARD};
use serde_json::{Value, json};
use tauri::{AppHandle, Manager};

use super::panel_ui::emit;
use crate::state::AppState;

const LIST_OP: &str = "listGoals";
const CREATE_OP: &str = "createGoal";
const ADD_CARD_OP: &str = "addGoalCard";
const MOVE_CARD_OP: &str = "moveGoalCard";
const GOALS_EVENT: &str = "goals";
const OP_KEY: &str = "op";

pub fn handle(app: &AppHandle, op: &str, payload: &Value) -> bool {
    let Some(board_op) = board_op(op) else {
        return false;
    };
    let board = GoalBoard::new(GoalStore::new(app.state::<AppState>().paths.goals_file()));
    let mut action = payload.clone();
    action[OP_KEY] = json!(board_op);
    let result = match board.apply(&action, unix_seconds()) {
        Ok(_) => json!({"ok": true, "goals": board.store().list()}),
        Err(error) => json!({"ok": false, "error": error}),
    };
    emit(app, GOALS_EVENT, result);
    true
}

fn board_op(op: &str) -> Option<&'static str> {
    match op {
        LIST_OP => Some(OP_LIST),
        CREATE_OP => Some(OP_CREATE),
        ADD_CARD_OP => Some(OP_ADD_CARD),
        MOVE_CARD_OP => Some(OP_MOVE_CARD),
        _ => None,
    }
}
