use std::fs;
use std::path::PathBuf;

use super::types::{Card, Column, EvidenceLink, Goal, GoalStatus};
use crate::settings::write_private;

pub const EMPTY_GOAL_TITLE_ERROR: &str = "Goal title cannot be empty.";
pub const EMPTY_CARD_TITLE_ERROR: &str = "Card title cannot be empty.";
pub const UNKNOWN_GOAL_ERROR: &str = "No goal with that id.";
pub const UNKNOWN_CARD_ERROR: &str = "No card with that id.";
const GOAL_ID_PREFIX: &str = "goal-";
const CARD_ID_PREFIX: &str = "card-";

#[derive(Debug, Clone)]
pub struct GoalStore {
    path: PathBuf,
}

impl GoalStore {
    pub fn new(path: PathBuf) -> Self {
        Self { path }
    }

    pub fn list(&self) -> Vec<Goal> {
        fs::read_to_string(&self.path)
            .ok()
            .and_then(|raw| serde_json::from_str(&raw).ok())
            .unwrap_or_default()
    }

    pub fn get(&self, goal_id: &str) -> Option<Goal> {
        self.list().into_iter().find(|goal| goal.id == goal_id)
    }

    pub fn create_goal(&self, title: &str, description: &str, now: u64) -> Result<Goal, String> {
        let title = non_empty(title, EMPTY_GOAL_TITLE_ERROR)?;
        let mut goals = self.list();
        let goal = Goal {
            id: next_id(GOAL_ID_PREFIX, goals.iter().map(|goal| goal.id.as_str())),
            title,
            description: description.trim().to_string(),
            status: GoalStatus::Active,
            cards: Vec::new(),
            created_at: now,
            updated_at: now,
        };
        goals.push(goal.clone());
        self.save(&goals)?;
        Ok(goal)
    }

    pub fn set_status(&self, goal_id: &str, status: GoalStatus, now: u64) -> Result<Goal, String> {
        self.edit_goal(goal_id, now, |goal| {
            goal.status = status;
            Ok(())
        })
    }

    pub fn remove_goal(&self, goal_id: &str) -> bool {
        let mut goals = self.list();
        let before = goals.len();
        goals.retain(|goal| goal.id != goal_id);
        goals.len() != before && self.save(&goals).is_ok()
    }

    pub fn add_card(
        &self,
        goal_id: &str,
        title: &str,
        detail: &str,
        now: u64,
    ) -> Result<Card, String> {
        let title = non_empty(title, EMPTY_CARD_TITLE_ERROR)?;
        let goal = self.edit_goal(goal_id, now, |goal| {
            let id = next_id(
                CARD_ID_PREFIX,
                goal.cards.iter().map(|card| card.id.as_str()),
            );
            goal.cards.push(Card {
                id,
                title,
                detail: detail.trim().to_string(),
                column: Column::Todo,
                evidence: Vec::new(),
                updated_at: now,
            });
            Ok(())
        })?;
        goal.cards
            .last()
            .cloned()
            .ok_or_else(|| UNKNOWN_CARD_ERROR.to_string())
    }

    pub fn move_card(
        &self,
        goal_id: &str,
        card_id: &str,
        column: Column,
        now: u64,
    ) -> Result<Goal, String> {
        self.edit_card(goal_id, card_id, now, |card| card.column = column)
    }

    pub fn link_evidence(
        &self,
        goal_id: &str,
        card_id: &str,
        link: EvidenceLink,
        now: u64,
    ) -> Result<Goal, String> {
        self.edit_card(goal_id, card_id, now, |card| {
            if !card.evidence.contains(&link) {
                card.evidence.push(link);
            }
        })
    }

    pub fn next_card(&self, goal_id: &str) -> Option<Card> {
        let goal = self.get(goal_id)?;
        let pick = |column| goal.cards_in(column).first().map(|card| (*card).clone());
        pick(Column::Doing).or_else(|| pick(Column::Todo))
    }

    fn edit_card(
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
            Ok(())
        })
    }

    fn edit_goal(
        &self,
        goal_id: &str,
        now: u64,
        change: impl FnOnce(&mut Goal) -> Result<(), String>,
    ) -> Result<Goal, String> {
        let mut goals = self.list();
        let goal = goals
            .iter_mut()
            .find(|goal| goal.id == goal_id)
            .ok_or_else(|| UNKNOWN_GOAL_ERROR.to_string())?;
        change(goal)?;
        goal.updated_at = now;
        let updated = goal.clone();
        self.save(&goals)?;
        Ok(updated)
    }

    fn save(&self, goals: &[Goal]) -> Result<(), String> {
        if let Some(parent) = self.path.parent() {
            fs::create_dir_all(parent).map_err(|error| error.to_string())?;
        }
        let raw = serde_json::to_string_pretty(goals).map_err(|error| error.to_string())?;
        write_private(&self.path, &raw).map_err(|error| error.to_string())
    }
}

fn non_empty(text: &str, error: &str) -> Result<String, String> {
    match text.trim() {
        "" => Err(error.to_string()),
        trimmed => Ok(trimmed.to_string()),
    }
}

fn next_id<'a>(prefix: &str, existing: impl Iterator<Item = &'a str>) -> String {
    let highest = existing
        .filter_map(|id| id.strip_prefix(prefix)?.parse::<u64>().ok())
        .max()
        .unwrap_or(0);
    format!("{prefix}{}", highest + 1)
}
