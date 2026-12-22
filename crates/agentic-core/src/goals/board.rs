use serde::Serialize;
use serde_json::Value;

use super::adapter::delegated_card_brief;
use super::store::{GoalStore, UNKNOWN_CARD_ERROR, UNKNOWN_GOAL_ERROR};
use super::types::{Column, EvidenceLink};
use crate::delegate::DelegateBrief;
use crate::replay::ReplayStore;

pub const UNKNOWN_OP_ERROR: &str = "Unknown goal_board op.";
pub const UNKNOWN_COLUMN_ERROR: &str = "Column must be todo, doing, done or blocked.";
pub const REPLAY_UNAVAILABLE_ERROR: &str = "Replay store is not available to validate evidence.";
pub const RUN_ID_REQUIRED_ERROR: &str = "Parameter 'run_id' is required.";
pub const OP_CREATE: &str = "create";
pub const OP_ADD_CARD: &str = "add_card";
pub const OP_MOVE_CARD: &str = "move_card";
pub const OP_LINK_EVIDENCE: &str = "link_evidence";
pub const OP_LIST: &str = "list";
pub const OP_DELEGATE_CARD: &str = "delegate_card";

#[derive(Debug, Clone)]
pub struct GoalBoard {
    store: GoalStore,
    replay: Option<ReplayStore>,
}

impl GoalBoard {
    pub fn new(store: GoalStore) -> Self {
        Self {
            store,
            replay: None,
        }
    }

    pub fn with_replay(mut self, replay: ReplayStore) -> Self {
        self.replay = Some(replay);
        self
    }

    pub fn store(&self) -> &GoalStore {
        &self.store
    }

    pub fn apply(&self, action: &Value, now: u64) -> Result<String, String> {
        match text(action, "op") {
            OP_CREATE => {
                let goal = self.store.create_goal(
                    text(action, "title"),
                    text(action, "description"),
                    now,
                )?;
                render(&goal)
            }
            OP_ADD_CARD => {
                let card = self.store.add_card(
                    text(action, "goal_id"),
                    text(action, "title"),
                    text(action, "detail"),
                    now,
                )?;
                render(&card)
            }
            OP_MOVE_CARD => {
                let column = parse_column(text(action, "column"))?;
                let goal = self.store.move_card(
                    text(action, "goal_id"),
                    text(action, "card_id"),
                    column,
                    now,
                )?;
                render(&goal)
            }
            OP_LINK_EVIDENCE => self.link_evidence(action, now),
            OP_LIST => render(&self.store.list()),
            _ => Err(UNKNOWN_OP_ERROR.to_string()),
        }
    }

    pub fn prepare_delegation(
        &self,
        goal_id: &str,
        card_id: &str,
        now: u64,
    ) -> Result<DelegateBrief, String> {
        let goal = self.store.get(goal_id).ok_or(UNKNOWN_GOAL_ERROR)?;
        let card = goal
            .cards
            .iter()
            .find(|card| card.id == card_id)
            .ok_or(UNKNOWN_CARD_ERROR)?;
        let brief = delegated_card_brief(&goal, card);
        self.store.move_card(goal_id, card_id, Column::Doing, now)?;
        Ok(brief)
    }

    fn link_evidence(&self, action: &Value, now: u64) -> Result<String, String> {
        let run_id = text(action, "run_id");
        if run_id.is_empty() {
            return Err(RUN_ID_REQUIRED_ERROR.to_string());
        }
        let replay = self.replay.as_ref().ok_or(REPLAY_UNAVAILABLE_ERROR)?;
        let link = EvidenceLink {
            run_id: run_id.to_string(),
            step: action["step"].as_u64().map(|step| step as u32),
        };
        let goal = self.store.link_replay_evidence(
            text(action, "goal_id"),
            text(action, "card_id"),
            link,
            replay,
            now,
        )?;
        render(&goal)
    }
}

pub fn parse_column(name: &str) -> Result<Column, String> {
    serde_json::from_value(Value::String(name.to_string()))
        .map_err(|_| UNKNOWN_COLUMN_ERROR.to_string())
}

fn text<'a>(action: &'a Value, key: &str) -> &'a str {
    action[key].as_str().unwrap_or_default().trim()
}

fn render<T: Serialize>(value: &T) -> Result<String, String> {
    serde_json::to_string_pretty(value).map_err(|error| error.to_string())
}
