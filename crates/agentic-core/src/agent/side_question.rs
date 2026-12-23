use serde_json::{Value, json};

use super::ports::{ActionExecutor, AgentUi, LlmPort};
use super::reply_slot::{ReplySlot, take_slot};
use super::runtime::AgentRuntime;

pub const SIDE_QUESTION_PROMPT: &str = "The user asked a quick SIDE question with /btw while the main work continues in the original session.\nRules:\n- Answer ONLY the side question, using the conversation above as context. Do not continue, redo, or critique the main task.\n- Do NOT call any tools, they are disabled for this side question. Answer directly in text.\n- If the conversation does not contain enough information to answer, say so plainly instead of guessing.\n- Be concise and direct.";
pub const SIDE_QUESTION_LABEL: &str = "Side question:";
pub const EMPTY_SIDE_QUESTION: &str = "Side question is empty.";
pub const SIDE_QUESTION_UNAVAILABLE: &str = "Side questions are not available with this model.";
pub const EMPTY_SIDE_ANSWER: &str = "The model returned an empty answer.";

pub const SIDE_QUESTION_COMMAND: &str = "/btw";

const ASSISTANT_ROLE: &str = "assistant";
const TOOL_CALLS_KEY: &str = "tool_calls";

pub fn parse_side_question(text: &str) -> Option<&str> {
    let rest = text.trim().strip_prefix(SIDE_QUESTION_COMMAND)?;
    if !rest.is_empty() && !rest.starts_with(char::is_whitespace) {
        return None;
    }
    Some(rest.trim())
}

fn is_completed_assistant_text(message: &Value) -> bool {
    if message["role"] != ASSISTANT_ROLE {
        return false;
    }
    message
        .get(TOOL_CALLS_KEY)
        .and_then(Value::as_array)
        .is_none_or(Vec::is_empty)
}

pub fn trim_snapshot_for_fork(history: &[Value]) -> Vec<Value> {
    let keep = history
        .iter()
        .rposition(is_completed_assistant_text)
        .map_or(0, |index| index + 1);
    history[..keep].to_vec()
}

pub fn fork_messages(history: &[Value], question: &str) -> Vec<Value> {
    let mut messages = trim_snapshot_for_fork(history);
    messages.push(json!({
        "role": "user",
        "content": format!("{SIDE_QUESTION_PROMPT}\n\n{SIDE_QUESTION_LABEL} {question}"),
    }));
    messages
}

#[derive(Debug)]
pub struct SideAnswer {
    slot: ReplySlot,
}

impl SideAnswer {
    pub fn poll(&self) -> Option<Result<String, String>> {
        let reply = take_slot(&self.slot)?;
        Some(reply.and_then(|reply| {
            let answer = reply.content.trim();
            if answer.is_empty() {
                return Err(EMPTY_SIDE_ANSWER.to_string());
            }
            Ok(answer.to_string())
        }))
    }
}

impl<E: ActionExecutor, L: LlmPort, U: AgentUi> AgentRuntime<E, L, U> {
    pub fn ask_side_question(&self, question: &str) -> Result<SideAnswer, String> {
        let question = question.trim();
        if question.is_empty() {
            return Err(EMPTY_SIDE_QUESTION.to_string());
        }
        let slot = ReplySlot::default();
        let messages = fork_messages(&self.state.messages, question);
        if !self.llm.ask_side(messages, slot.clone()) {
            return Err(SIDE_QUESTION_UNAVAILABLE.to_string());
        }
        Ok(SideAnswer { slot })
    }
}
