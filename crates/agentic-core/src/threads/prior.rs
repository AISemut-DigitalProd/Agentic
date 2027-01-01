use serde_json::Value;

use super::prior_turns::{conversation_turns, is_assistant, is_user, user_prompts};
use super::topic::topic_related;

pub const PRIOR_MESSAGE_LIMIT: usize = 12;
const SHORT_PROMPT_WORDS: usize = 6;
const MIN_TURNS_TO_TRIM: usize = 2;

pub fn prior_messages(history: &[Value], task: &str) -> Vec<Value> {
    let turns = conversation_turns(history);
    let skip = turns.len().saturating_sub(PRIOR_MESSAGE_LIMIT);
    let mut recent: Vec<Value> = turns.into_iter().skip(skip).collect();
    let short_reply = task.split_whitespace().count() <= SHORT_PROMPT_WORDS;
    if !short_reply {
        while recent.first().is_some_and(is_assistant) {
            recent.remove(0);
        }
    }
    if !is_related(&recent, task) && recent.len() > MIN_TURNS_TO_TRIM {
        let latest_user = recent.iter().rposition(is_user).unwrap_or(0);
        recent.drain(..latest_user);
    }
    recent
}

fn is_related(recent: &[Value], task: &str) -> bool {
    let prompts = user_prompts(recent);
    prompts.is_empty()
        || task.split_whitespace().count() <= SHORT_PROMPT_WORDS
        || prompts.iter().any(|previous| topic_related(previous, task))
}
