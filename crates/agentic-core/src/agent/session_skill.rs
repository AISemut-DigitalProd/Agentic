use serde_json::Value;

use super::ports::{ActionExecutor, AgentUi, LlmPort};
use super::runtime::AgentRuntime;

pub const NO_SESSION_FOR_SKILL: &str = "No agent session to turn into a skill.";
const TRANSCRIPT_MESSAGES: usize = 8;
const MESSAGE_CHARS: usize = 400;
const USER_ROLE: &str = "user";

impl<E: ActionExecutor, L: LlmPort, U: AgentUi> AgentRuntime<E, L, U> {
    pub fn session_skill_task(&self) -> Option<String> {
        let messages = self.thread_messages();
        let task = session_task(&self.state.task, &messages)?;
        Some(format!(
            "Turn the previous session into a reusable skill and save it with create_skill. Write concise markdown: title, goal, prerequisites, numbered steps, verification, notes (max 40 lines). Do not repeat the task itself.\n\nTask: {task}\n\nAction transcript:\n{}",
            transcript(&messages)
        ))
    }
}

fn session_task(current: &str, messages: &[Value]) -> Option<String> {
    let current = current.trim();
    if !current.is_empty() {
        return Some(current.to_string());
    }
    messages
        .iter()
        .find(|message| message["role"] == USER_ROLE)
        .and_then(|message| message["content"].as_str())
        .map(str::trim)
        .filter(|text| !text.is_empty())
        .map(str::to_string)
}

fn transcript(messages: &[Value]) -> String {
    let start = messages.len().saturating_sub(TRANSCRIPT_MESSAGES);
    messages[start..]
        .iter()
        .filter_map(|message| message["content"].as_str())
        .map(|text| text.chars().take(MESSAGE_CHARS).collect::<String>())
        .collect::<Vec<_>>()
        .join("\n")
}
