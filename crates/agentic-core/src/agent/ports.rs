use std::collections::HashSet;
use std::future::Future;
use std::pin::Pin;

use serde_json::Value;

use super::completion::ActionOutcome;
use super::reply_slot::ReplySlot;
use crate::llm::{MixtureStage, ModelHints};

pub const NO_ACTIVE_TAB: &str = "No active tab.";

pub type EvalFuture = Pin<Box<dyn Future<Output = Result<Value, String>> + Send>>;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PageView {
    pub tab_id: u64,
    pub url: String,
    pub host: String,
}

pub trait ActionExecutor {
    fn execute(&mut self, action: &Value) -> ActionOutcome;

    fn page_view(&self) -> Option<PageView> {
        None
    }

    fn tab_host(&self, _index: usize) -> Option<String> {
        None
    }

    fn prefetch(&self, _actions: &[Value]) {}
}

pub trait LlmPort {
    fn start(&self, messages: Vec<Value>, sink: ReplySlot);

    fn ready(&self) -> Result<(), String> {
        Ok(())
    }

    fn begin_step(&self, _step: u32) {}

    fn cancel_in_flight(&self) {}

    fn set_model_hints(&self, _hints: ModelHints) {}

    fn has_fallback(&self, _skip: &[String]) -> bool {
        false
    }

    fn rotates_models(&self) -> bool {
        false
    }

    fn set_loaded_tools(&self, _names: HashSet<String>) {}

    fn set_plan_mode(&self, _enabled: bool) {}

    fn context_window_tokens(&self) -> u32 {
        0
    }

    fn summarize(&self, _messages: Vec<Value>, _sink: ReplySlot) -> bool {
        false
    }

    fn ask_side(&self, _messages: Vec<Value>, _sink: ReplySlot) -> bool {
        false
    }

    fn mixture(&self, _stage: MixtureStage, _messages: Vec<Value>, _sink: ReplySlot) -> bool {
        false
    }

    fn page_fingerprint(&self) -> String {
        String::new()
    }

    fn screen_change(&self) -> String {
        String::new()
    }

    fn reject_mark(&self, _action: &Value) -> Option<String> {
        None
    }
}

pub trait AgentUi {
    fn log(&self, line: &str);
    fn status(&self, text: &str);
    fn stream_notice(&self, _text: &str) {}
    fn output(&self, _item: &Value) {}
    fn output_removed(&self, _id: &str) {}
}

pub trait BrowserPort: Send + Sync {
    fn has_active_page(&self) -> bool;
    fn eval(&self, js: &str) -> EvalFuture;
}
