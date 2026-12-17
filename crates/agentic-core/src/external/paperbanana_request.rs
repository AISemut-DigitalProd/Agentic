use serde_json::Value;

const DEFAULT_TASK: &str = "diagram";
const DEFAULT_ASPECT_RATIO: &str = "16:9";
const DEFAULT_EXP_MODE: &str = "demo_full";
const DEFAULT_CRITIC_ROUNDS: u64 = 2;
const DEFAULT_CANDIDATES: u64 = 1;
const MAX_CRITIC_ROUNDS: u64 = 3;
const MAX_CANDIDATES: u64 = 4;
const TASKS: [&str; 2] = ["diagram", "plot"];
const ASPECT_RATIOS: [&str; 4] = ["21:9", "16:9", "3:2", "4:3"];
const EXP_MODES: [&str; 2] = ["demo_full", "demo_planner_critic"];
const NUL: char = '\0';

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PaperBananaRequest {
    pub content: String,
    pub caption: String,
    pub task: String,
    pub aspect_ratio: String,
    pub max_critic_rounds: u64,
    pub num_candidates: u64,
    pub exp_mode: String,
}

impl PaperBananaRequest {
    pub fn from_action(action: &Value) -> Self {
        let trimmed =
            |key: &str, fallback: &str| action[key].as_str().unwrap_or(fallback).trim().to_string();
        let count = |key: &str, fallback: u64, max: u64| {
            action[key].as_u64().unwrap_or(fallback).clamp(1, max)
        };
        Self {
            content: action["content"].as_str().unwrap_or_default().to_string(),
            caption: action["caption"].as_str().unwrap_or_default().to_string(),
            task: trimmed("task", DEFAULT_TASK),
            aspect_ratio: trimmed("aspect_ratio", DEFAULT_ASPECT_RATIO),
            max_critic_rounds: count(
                "max_critic_rounds",
                DEFAULT_CRITIC_ROUNDS,
                MAX_CRITIC_ROUNDS,
            ),
            num_candidates: count("num_candidates", DEFAULT_CANDIDATES, MAX_CANDIDATES),
            exp_mode: trimmed("exp_mode", DEFAULT_EXP_MODE),
        }
    }

    pub fn validate(&self) -> Result<(), String> {
        if self.content.trim().is_empty() {
            return Err("content must not be empty: pass the methodology text.".into());
        }
        if self.caption.trim().is_empty() {
            return Err(
                "caption must not be empty: pass the figure caption / visual intent.".into(),
            );
        }
        if self.content.contains(NUL) || self.caption.contains(NUL) {
            return Err("content and caption must not contain null bytes.".into());
        }
        if !TASKS.contains(&self.task.as_str()) {
            return Err(format!(
                "task must be \"diagram\" or \"plot\" (got {:?}).",
                self.task
            ));
        }
        if !ASPECT_RATIOS.contains(&self.aspect_ratio.as_str()) {
            return Err(format!(
                "aspect_ratio must be one of 21:9, 16:9, 3:2, 4:3 (got {:?}).",
                self.aspect_ratio
            ));
        }
        if !EXP_MODES.contains(&self.exp_mode.as_str()) {
            return Err(format!(
                "exp_mode must be \"demo_full\" or \"demo_planner_critic\" (got {:?}).",
                self.exp_mode
            ));
        }
        Ok(())
    }
}
