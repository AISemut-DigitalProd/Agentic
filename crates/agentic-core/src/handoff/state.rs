use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::agent::{Milestone, MilestoneStatus};

const NEXT_MILESTONE_PREFIX: &str = "Lanjutkan milestone berikutnya: ";
const DEFAULT_NEXT_ACTION: &str =
    "Inspect the current page and continue until the task is complete.";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HandoffState {
    pub original_goal: String,
    pub current_url: String,
    pub completed_milestones: Vec<String>,
    pub current_state_summary: String,
    pub next_exact_action: String,
    pub remaining_milestones: Vec<String>,
    pub cycle_index: u32,
    pub reason: String,
}

pub struct HandoffInput<'a> {
    pub action: Option<&'a Value>,
    pub original_goal: &'a str,
    pub fallback_url: &'a str,
    pub milestones: &'a [Milestone],
    pub last_summary: &'a str,
    pub cycle_index: u32,
    pub reason: &'a str,
}

impl HandoffState {
    pub fn from_action(input: &HandoffInput<'_>) -> Self {
        let completed = listed(input.action, "completed_milestones")
            .unwrap_or_else(|| titles(input.milestones, |status| status == MilestoneStatus::Done));
        let remaining = listed(input.action, "remaining_milestones")
            .unwrap_or_else(|| titles(input.milestones, |status| status != MilestoneStatus::Done));
        let default_next = remaining
            .first()
            .map(|title| format!("{NEXT_MILESTONE_PREFIX}{title}"))
            .unwrap_or_else(|| DEFAULT_NEXT_ACTION.to_string());
        Self {
            original_goal: input.original_goal.to_string(),
            current_url: text(input.action, "current_url")
                .unwrap_or(input.fallback_url.to_string()),
            completed_milestones: completed,
            current_state_summary: text(input.action, "current_state_summary")
                .unwrap_or(input.last_summary.to_string()),
            next_exact_action: text(input.action, "next_exact_action").unwrap_or(default_next),
            remaining_milestones: remaining,
            cycle_index: input.cycle_index,
            reason: input.reason.to_string(),
        }
    }
}

fn listed(action: Option<&Value>, key: &str) -> Option<Vec<String>> {
    let items: Vec<String> = action?
        .get(key)?
        .as_array()?
        .iter()
        .filter_map(|item| item.as_str().map(|s| s.trim().to_string()))
        .filter(|item| !item.is_empty())
        .collect();
    (!items.is_empty()).then_some(items)
}

fn text(action: Option<&Value>, key: &str) -> Option<String> {
    action?
        .get(key)?
        .as_str()
        .filter(|value| !value.trim().is_empty())
        .map(str::to_string)
}

fn titles(milestones: &[Milestone], keep: impl Fn(MilestoneStatus) -> bool) -> Vec<String> {
    milestones
        .iter()
        .filter(|milestone| keep(milestone.status))
        .map(|milestone| milestone.title.clone())
        .collect()
}
