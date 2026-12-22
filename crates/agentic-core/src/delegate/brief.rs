use serde_json::{Value, json};

use super::card_ref::CardRef;
use crate::safety::fence_untrusted_content;

pub const DEFAULT_ROLE: &str = "worker";
pub const GOAL_REQUIRED: &str = "Parameter 'goal' is required.";
pub const CONTEXT_CHARS: usize = 12_000;
pub const EXTRACT_CHARS: usize = 5_000;
pub const WORKER_FAILED_MARKER: &str = "[Worker failed";
const EXTRACT_SOURCE: &str = "web_extract";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DelegateBrief {
    pub goal: String,
    pub role: String,
    pub context: String,
    pub url: String,
    pub worker: Option<String>,
    pub card: Option<CardRef>,
}

impl DelegateBrief {
    pub fn from_action(action: &Value) -> Result<Self, String> {
        let goal = trimmed(action, "goal");
        if goal.is_empty() {
            return Err(GOAL_REQUIRED.into());
        }
        let role = match trimmed(action, "role") {
            role if role.is_empty() => DEFAULT_ROLE.to_string(),
            role => role,
        };
        let worker = Some(trimmed(action, "worker")).filter(|label| !label.is_empty());
        Ok(Self {
            goal,
            role,
            context: trimmed(action, "context"),
            url: trimmed(action, "url"),
            worker,
            card: None,
        })
    }
}

pub fn worker_messages(brief: &DelegateBrief, extracted: Option<&str>) -> Vec<Value> {
    let mut seed = format!("Role: {}\nWorker goal: {}", brief.role, brief.goal);
    if !brief.context.is_empty() {
        let context: String = brief.context.chars().take(CONTEXT_CHARS).collect();
        seed.push_str(&format!("\n\nContext from the orchestrator:\n{context}"));
    }
    if let Some(page) = extracted {
        let page: String = page.chars().take(EXTRACT_CHARS).collect();
        let fenced = fence_untrusted_content(EXTRACT_SOURCE, &page);
        seed.push_str(&format!(
            "\n\nExtracted content from {}:\n{fenced}",
            brief.url
        ));
    }
    let system = format!(
        "You are an AISemut_Agentic sub-agent worker with the role '{}'. Focus on that role, use the provided context, and give a concise, factual answer straight to the point.",
        brief.role
    );
    vec![
        json!({"role": "system", "content": system}),
        json!({"role": "user", "content": seed}),
    ]
}

pub fn worker_report(role: &str, reply: Result<(String, String), String>) -> String {
    match reply {
        Ok((text, model)) => format!("[Worker: {model} | Role: {role}]\n{text}"),
        Err(error) => format!("{WORKER_FAILED_MARKER} | Role: {role}]: {error}"),
    }
}

fn trimmed(action: &Value, key: &str) -> String {
    action[key].as_str().unwrap_or_default().trim().to_string()
}
