use serde_json::Value;

use super::completion::ActionOutcome;
use super::ports::{ActionExecutor, AgentUi, LlmPort};
use super::runtime::AgentRuntime;
use crate::checkpoint::unix_seconds;
use crate::delegate::CardRef;
use crate::goals::{GoalBoard, OP_DELEGATE_CARD, apply_card_report};
use crate::safety::fence_untrusted_content;

pub const GOALS_UNAVAILABLE: &str = "Goal board is not configured.";
const GOAL_LABEL: &str = "goal_board";
const ERROR_PREFIX: &str = "Error:";

impl<E: ActionExecutor, L: LlmPort, U: AgentUi> AgentRuntime<E, L, U> {
    pub fn with_goals(mut self, board: GoalBoard) -> Self {
        self.goals = Some(board);
        self
    }

    pub(super) fn goal_board(&mut self, action: &Value) -> ActionOutcome {
        let Some(board) = self.goals.as_ref() else {
            return observe(GOALS_UNAVAILABLE.to_string());
        };
        let now = unix_seconds();
        if action["op"].as_str() != Some(OP_DELEGATE_CARD) {
            return observe(
                board
                    .apply(action, now)
                    .map(|text| fence_untrusted_content(GOAL_LABEL, &text))
                    .unwrap_or_else(error_text),
            );
        }
        let goal_id = action["goal_id"].as_str().unwrap_or_default().trim();
        let card_id = action["card_id"].as_str().unwrap_or_default().trim();
        match board.prepare_delegation(goal_id, card_id, now) {
            Ok(brief) => self.launch_brief(brief),
            Err(error) => observe(error_text(error)),
        }
    }

    pub(super) fn settle_card(&self, card: Option<&CardRef>, report: &str) {
        let (Some(board), Some(card)) = (self.goals.as_ref(), card) else {
            return;
        };
        if let Err(error) = apply_card_report(board.store(), card, report, unix_seconds()) {
            self.ui.log(&error);
        }
    }
}

fn observe(observation: String) -> ActionOutcome {
    ActionOutcome::Continue { observation }
}

fn error_text(error: String) -> String {
    format!("{ERROR_PREFIX} {error}")
}
