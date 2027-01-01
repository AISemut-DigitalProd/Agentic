use serde_json::Value;

use super::completion::ActionOutcome;
use super::ports::{ActionExecutor, AgentUi, LlmPort};
use super::runtime::AgentRuntime;
use crate::harness::{
    add_manual_lesson_at, format_lessons, format_status, load_library_at, prune_lesson_at,
    vote_lesson_at,
};

impl<E: ActionExecutor, L: LlmPort, U: AgentUi> AgentRuntime<E, L, U> {
    pub(super) fn self_improve(&mut self, action: &Value) -> ActionOutcome {
        let Some(setup) = self.harness.as_ref() else {
            return ActionOutcome::Continue {
                observation: "Self-improvement harness is not configured.".to_string(),
            };
        };
        let path = setup.library.clone();
        let op = action["op"].as_str().unwrap_or("status").trim();
        let observation = match op {
            "status" => format_status(&load_library_at(&path)),
            "lessons" => format_lessons(&load_library_at(&path), false),
            "needs_review" => format_lessons(&load_library_at(&path), true),
            "reflect" => self.record_manual_lesson(&path, action),
            "upvote" => self.vote_lesson(&path, action, true),
            "downvote" => self.vote_lesson(&path, action, false),
            "prune_lesson" => {
                let id = action["id"].as_str().unwrap_or_default().trim();
                prune_lesson_at(&path, id).unwrap_or_else(|e| e)
            }
            other => format!(
                "Unknown self_improve op '{other}'. Use status, lessons, reflect, upvote, downvote, prune_lesson, or needs_review."
            ),
        };
        self.ui.log(&format!("self_improve({op})"));
        ActionOutcome::Continue { observation }
    }

    fn record_manual_lesson(&self, path: &std::path::Path, action: &Value) -> String {
        let lesson = action["lesson"].as_str().unwrap_or_default();
        let scope = action["scope"].as_str().unwrap_or("general");
        let kind = action["kind"].as_str().unwrap_or("rule");
        let keywords: Vec<String> = action["keywords"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|v| v.as_str().map(str::to_string))
            .collect();
        match add_manual_lesson_at(path, kind, scope, lesson, &keywords) {
            Ok(entry) => format!("Saved lesson [{}]: {}", entry.id, entry.lesson),
            Err(error) => error,
        }
    }

    fn vote_lesson(&self, path: &std::path::Path, action: &Value, positive: bool) -> String {
        let id = action["id"].as_str().unwrap_or_default().trim();
        match vote_lesson_at(path, id, positive) {
            Ok(entry) => format!(
                "Updated lesson [{}]: +{} -{}",
                entry.id, entry.successes, entry.failures
            ),
            Err(error) => error,
        }
    }
}
