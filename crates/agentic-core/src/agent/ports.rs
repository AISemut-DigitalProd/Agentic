use std::future::Future;
use std::pin::Pin;

use serde_json::Value;

use super::completion::ActionOutcome;
use super::reply_slot::ReplySlot;

pub const NO_ACTIVE_TAB: &str = "No active tab.";

pub type EvalFuture = Pin<Box<dyn Future<Output = Result<Value, String>> + Send>>;

pub trait ActionExecutor {
    fn execute(&mut self, action: &Value) -> ActionOutcome;
}

pub trait LlmPort {
    fn start(&self, messages: Vec<Value>, sink: ReplySlot);

    fn ready(&self) -> Result<(), String> {
        Ok(())
    }

    fn begin_step(&self, _step: u32) {}
}

pub trait AgentUi {
    fn log(&self, line: &str);
    fn status(&self, text: &str);
    fn stream_notice(&self, _text: &str) {}
}

pub trait BrowserPort: Send + Sync {
    fn has_active_page(&self) -> bool;
    fn eval(&self, js: &str) -> EvalFuture;
}
