#![allow(dead_code)]

use std::sync::{Arc, Mutex};

use agentic_core::delegate::{ExtractFuture, WorkerFuture, WorkerPort};
use agentic_core::llm::ModelSpec;
use serde_json::Value;
use tokio::sync::Semaphore;

#[derive(Clone)]
pub struct FakeWorkers {
    pub started: Arc<Mutex<Vec<Vec<Value>>>>,
    pub release: Arc<Semaphore>,
}

impl Default for FakeWorkers {
    fn default() -> Self {
        Self {
            started: Arc::default(),
            release: Arc::new(Semaphore::new(0)),
        }
    }
}

impl FakeWorkers {
    pub fn started_count(&self) -> usize {
        self.started.lock().unwrap().len()
    }
}

impl WorkerPort for FakeWorkers {
    fn run(&self, models: Vec<ModelSpec>, messages: Vec<Value>) -> WorkerFuture {
        self.started.lock().unwrap().push(messages);
        let release = self.release.clone();
        let model = models.first().map(|m| m.label.clone()).unwrap_or_default();
        Box::pin(async move {
            release.acquire().await.unwrap().forget();
            Ok(("worker answer".to_string(), model))
        })
    }

    fn extract(&self, url: &str) -> ExtractFuture {
        let page = format!("page text of {url}");
        Box::pin(async move { Ok(page) })
    }
}
