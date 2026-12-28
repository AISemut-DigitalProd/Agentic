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
const REMOVE_OP: &str = "removeGoal";
const GOAL_ID_KEY: &str = "goal_id";
const GOAL_MISSING_MESSAGE: &str = "Goal tidak ditemukan.";
const GOALS_EVENT: &str = "goals";
const OP_KEY: &str = "op";

pub fn handle(app: &AppHandle, op: &str, payload: &Value) -> bool {
    if op == REMOVE_OP {
        remove_goal(app, payload);
        return true;
    }
    let Some(board_op) = board_op(op) else {
        return false;
    };
    let board = GoalBoard::new(goal_store(app));
    let mut action = payload.clone();
    action[OP_KEY] = json!(board_op);
    let result = match board.apply(&action, unix_seconds()) {
        Ok(_) => json!({"ok": true, "goals": board.store().list()}),
        Err(error) => json!({"ok": false, "error": error}),
    };
    emit(app, GOALS_EVENT, result);
    true
}

fn goal_store(app: &AppHandle) -> GoalStore {
    GoalStore::new(app.state::<AppState>().paths.goals_file())
}

fn remove_goal(app: &AppHandle, payload: &Value) {
    let store = goal_store(app);
    let goal_id = payload[GOAL_ID_KEY].as_str().unwrap_or_default();
    let result = if store.remove_goal(goal_id) {
        json!({"ok": true, "goals": store.list()})
    } else {
        json!({"ok": false, "error": GOAL_MISSING_MESSAGE, "goals": store.list()})
    };
    emit(app, GOALS_EVENT, result);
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
