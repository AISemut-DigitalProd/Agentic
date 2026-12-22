use std::fs;

use super::locking::FileLock;
use super::store::{GoalStore, UNKNOWN_CARD_ERROR, UNKNOWN_GOAL_ERROR};
use super::types::{Card, Goal};
use crate::settings::write_private;

impl GoalStore {
    pub(super) fn transact<T>(
        &self,
        change: impl FnOnce(&mut Vec<Goal>) -> Result<T, String>,
    ) -> Result<T, String> {
        let _lock = FileLock::acquire(&self.path)?;
        let mut goals = self.list();
        let value = change(&mut goals)?;
        self.save(&goals)?;
        Ok(value)
    }

    pub(super) fn edit_goal(
        &self,
        goal_id: &str,
        now: u64,
        change: impl FnOnce(&mut Goal) -> Result<(), String>,
    ) -> Result<Goal, String> {
        self.transact(|goals| {
            let goal = goals
                .iter_mut()
                .find(|goal| goal.id == goal_id)
                .ok_or_else(|| UNKNOWN_GOAL_ERROR.to_string())?;
            change(goal)?;
            goal.updated_at = now;
            Ok(goal.clone())
        })
    }

    pub(super) fn edit_card(
        &self,
        goal_id: &str,
        card_id: &str,
        now: u64,
        change: impl FnOnce(&mut Card),
    ) -> Result<Goal, String> {
        self.edit_goal(goal_id, now, |goal| {
            let card = goal
                .cards
                .iter_mut()
                .find(|card| card.id == card_id)
                .ok_or_else(|| UNKNOWN_CARD_ERROR.to_string())?;
            change(card);
            card.updated_at = now;
            goal.refresh_status();
            Ok(())
        })
    }

    fn save(&self, goals: &[Goal]) -> Result<(), String> {
        if let Some(parent) = self.path.parent() {
            fs::create_dir_all(parent).map_err(|error| error.to_string())?;
        }
        let raw = serde_json::to_string_pretty(goals).map_err(|error| error.to_string())?;
        write_private(&self.path, &raw).map_err(|error| error.to_string())
    }
}
