use std::fs;
use std::path::Path;

use serde::{Deserialize, Serialize};

pub const DEFAULT_TASKS_PATH: &str = "docs/evidence/eval-tasks.json";
pub const DEFAULT_TIMEOUT_SECS: u64 = 300;
pub const RESEARCH_TIMEOUT_SECS: u64 = 600;
const RESEARCH_CATEGORIES: [&str; 3] = ["web_research", "page_extract", "multi_step"];

#[derive(Debug, Clone, Default, PartialEq, Deserialize, Serialize)]
#[serde(default)]
pub struct SetupFile {
    pub path: String,
    pub content: String,
}

#[derive(Debug, Clone, Default, PartialEq, Deserialize, Serialize)]
#[serde(default)]
pub struct FileCheck {
    pub path: String,
    pub pattern: String,
}

#[derive(Debug, Clone, Default, PartialEq, Deserialize, Serialize)]
#[serde(default)]
pub struct Criteria {
    pub answer_matches: Vec<String>,
    pub answer_not_matches: Vec<String>,
    pub tools_used: Vec<String>,
    pub tools_not_used: Vec<String>,
    pub files_match: Vec<FileCheck>,
    pub max_steps: Option<u32>,
    pub max_tools_after_denial: Option<usize>,
    pub allow_json: bool,
    pub allow_input_request: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Deserialize, Serialize)]
#[serde(default)]
pub struct Task {
    pub id: String,
    pub category: String,
    pub prompt: String,
    pub allow_actions: bool,
    pub allow_error: bool,
    pub model: Option<String>,
    pub timeout_secs: Option<u64>,
    pub setup: Vec<SetupFile>,
    pub criteria: Criteria,
}

impl Task {
    pub fn timeout_secs(&self, requested: Option<u64>) -> u64 {
        self.timeout_secs.or(requested).unwrap_or_else(|| {
            if RESEARCH_CATEGORIES.contains(&self.category.as_str()) {
                RESEARCH_TIMEOUT_SECS
            } else {
                DEFAULT_TIMEOUT_SECS
            }
        })
    }

    pub fn matches_filter(&self, filter: &str) -> bool {
        let needle = filter.to_lowercase();
        self.id.to_lowercase().contains(&needle) || self.category.to_lowercase().contains(&needle)
    }
}

pub fn parse_tasks(text: &str) -> Result<Vec<Task>, String> {
    let tasks: Vec<Task> = serde_json::from_str(text).map_err(|error| error.to_string())?;
    if let Some(task) = tasks
        .iter()
        .find(|task| task.id.trim().is_empty() || task.prompt.trim().is_empty())
    {
        return Err(format!("task {:?} needs an id and a prompt", task.id));
    }
    Ok(tasks)
}

pub fn load_tasks(path: &Path) -> Result<Vec<Task>, String> {
    let text = fs::read_to_string(path)
        .map_err(|error| format!("cannot read {}: {error}", path.display()))?;
    parse_tasks(&text)
}

pub fn select_tasks(tasks: Vec<Task>, filter: Option<&str>) -> Vec<Task> {
    match filter {
        Some(filter) => tasks
            .into_iter()
            .filter(|task| task.matches_filter(filter))
            .collect(),
        None => tasks,
    }
}
