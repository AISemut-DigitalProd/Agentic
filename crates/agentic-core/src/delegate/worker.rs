use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;

use serde_json::Value;

use crate::llm::{ChatRequest, LlmClient, ModelSpec, SwitchMode};
use crate::net::{FetchPolicy, web_extract};

pub type WorkerReply = Result<(String, String), String>;
pub type WorkerFuture = Pin<Box<dyn Future<Output = WorkerReply> + Send>>;
pub type ExtractFuture = Pin<Box<dyn Future<Output = Result<String, String>> + Send>>;

pub trait WorkerPort: Send + Sync {
    fn run(&self, models: Vec<ModelSpec>, messages: Vec<Value>) -> WorkerFuture;
    fn extract(&self, url: &str) -> ExtractFuture;
}

pub struct LlmWorkers {
    client: Arc<LlmClient>,
    template: ChatRequest,
}

impl LlmWorkers {
    pub fn new(client: Arc<LlmClient>, template: ChatRequest) -> Self {
        Self { client, template }
    }
}

impl WorkerPort for LlmWorkers {
    fn run(&self, models: Vec<ModelSpec>, messages: Vec<Value>) -> WorkerFuture {
        let client = self.client.clone();
        let request = ChatRequest {
            priority_count: models.len(),
            models,
            mode: SwitchMode::Priority,
            messages,
            tools: Vec::new(),
            ..self.template.clone()
        };
        Box::pin(async move {
            let reply = client.chat(request).await?;
            Ok((reply.content, reply.model))
        })
    }

    fn extract(&self, url: &str) -> ExtractFuture {
        let url = url.to_string();
        Box::pin(async move { web_extract(&url, &FetchPolicy::public()).await })
    }
}
