use serde::{Deserialize, Serialize};

use crate::todo::{TodoItem, TodoStatus};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MilestoneStatus {
    Pending,
    InProgress,
    Done,
    Failed,
}

impl MilestoneStatus {
    pub fn from_str_loose(raw: &str) -> Self {
        match raw.trim().to_ascii_lowercase().as_str() {
            "done" | "completed" | "complete" | "selesai" => Self::Done,
            "in_progress" | "active" | "working" | "running" => Self::InProgress,
            "failed" | "error" | "blocked" => Self::Failed,
            _ => Self::Pending,
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Pending => "pending",
            Self::InProgress => "in_progress",
            Self::Done => "done",
            Self::Failed => "failed",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Milestone {
    pub title: String,
    pub status: MilestoneStatus,
    #[serde(default)]
    pub note: String,
}

impl Milestone {
    pub fn new(title: impl Into<String>, status: MilestoneStatus) -> Self {
        Self {
            title: title.into(),
            status,
            note: String::new(),
        }
    }
}

pub fn visible_plan(milestones: &[Milestone], todos: &[TodoItem]) -> Vec<Milestone> {
    if !milestones.is_empty() {
        return milestones.to_vec();
    }
    todos
        .iter()
        .filter_map(|item| {
            let status = match item.status {
                TodoStatus::Pending => MilestoneStatus::Pending,
                TodoStatus::InProgress => MilestoneStatus::InProgress,
                TodoStatus::Completed => MilestoneStatus::Done,
                TodoStatus::Cancelled => return None,
            };
            Some(Milestone::new(item.content.clone(), status))
        })
        .collect()
}
