use serde_json::Value;

use super::completion::ActionOutcome;
use super::reply_slot::ReplySlot;

pub trait ActionExecutor {
    fn execute(&mut self, action: &Value) -> ActionOutcome;
}

pub trait LlmPort {
    fn start(&self, messages: Vec<Value>, sink: ReplySlot);
}

pub trait AgentUi {
    fn log(&self, line: &str);
    fn status(&self, text: &str);
}
