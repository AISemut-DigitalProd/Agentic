#![allow(dead_code)]

use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

use agentic_core::delegate::{ExtractFuture, WorkerFuture, WorkerPort};
use agentic_core::llm::ModelSpec;
use serde_json::Value;

const MODEL_LABEL: &str = "scripted";

#[derive(Clone, Default)]
pub struct ScriptedWorkers {
    replies: Arc<Mutex<VecDeque<String>>>,
    pub seen: Arc<Mutex<Vec<Vec<Value>>>>,
}

impl ScriptedWorkers {
    pub fn replying(replies: &[&str]) -> Self {
        Self {
            replies: Arc::new(Mutex::new(replies.iter().map(|r| r.to_string()).collect())),
            seen: Arc::default(),
        }
    }

    pub fn calls(&self) -> usize {
        self.seen.lock().unwrap().len()
    }
}

impl WorkerPort for ScriptedWorkers {
    fn run(&self, _models: Vec<ModelSpec>, messages: Vec<Value>) -> WorkerFuture {
        self.seen.lock().unwrap().push(messages);
        let reply = self.replies.lock().unwrap().pop_front();
        Box::pin(async move {
            reply
                .map(|text| (text, MODEL_LABEL.to_string()))
                .ok_or_else(|| "script exhausted".to_string())
        })
    }

    fn extract(&self, url: &str) -> ExtractFuture {
        let page = format!("page text of {url}");
        Box::pin(async move { Ok(page) })
    }
}
