use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;

use serde_json::{Value, json};

use super::rpc::{CLIENT_NAME, METHOD_NOT_FOUND};
use super::server_requests::{HandlerFuture, ServerRequestHandler};
use crate::llm::{ChatRequest, LlmClient};

pub const CREATE_MESSAGE: &str = "sampling/createMessage";
pub const SAMPLING_ERROR_PREFIX: &str = "sampling error: ";

pub type SampleFuture = Pin<Box<dyn Future<Output = Result<String, String>> + Send>>;

pub trait SamplingPort: Send + Sync {
    fn sample(&self, messages: Vec<Value>) -> SampleFuture;
}

pub struct LlmSampler {
    client: Arc<LlmClient>,
    template: ChatRequest,
}

impl LlmSampler {
    pub fn new(client: Arc<LlmClient>, template: ChatRequest) -> Self {
        Self { client, template }
    }
}

impl SamplingPort for LlmSampler {
    fn sample(&self, messages: Vec<Value>) -> SampleFuture {
        let client = self.client.clone();
        let request = ChatRequest {
            messages,
            tools: Vec::new(),
            ..self.template.clone()
        };
        Box::pin(async move { client.chat(request).await.map(|reply| reply.content) })
    }
}

pub struct SamplingHandler {
    sampler: Arc<dyn SamplingPort>,
}

impl SamplingHandler {
    pub fn new(sampler: Arc<dyn SamplingPort>) -> Self {
        Self { sampler }
    }
}

impl ServerRequestHandler for SamplingHandler {
    fn handle(&self, method: &str, params: Value) -> HandlerFuture {
        if method != CREATE_MESSAGE {
            let message = format!("Method not supported by client: {method}");
            return Box::pin(async move { Err((METHOD_NOT_FOUND, message)) });
        }
        let messages = sampling_messages(&params);
        let sampled = self.sampler.sample(messages);
        Box::pin(async move {
            let text = sampled
                .await
                .unwrap_or_else(|error| format!("{SAMPLING_ERROR_PREFIX}{error}"));
            Ok(json!({
                "role": "assistant",
                "content": {"type": "text", "text": text},
                "model": CLIENT_NAME
            }))
        })
    }
}

pub fn sampling_messages(params: &Value) -> Vec<Value> {
    let system = params["systemPrompt"]
        .as_str()
        .filter(|prompt| !prompt.trim().is_empty())
        .map(|prompt| json!({"role": "system", "content": prompt}));
    let turns = params["messages"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|message| {
            let role = message["role"].as_str().unwrap_or("user");
            json!({"role": role, "content": content_text(&message["content"])})
        });
    system.into_iter().chain(turns).collect()
}

fn content_text(content: &Value) -> String {
    if let Some(text) = content.as_str() {
        return text.to_string();
    }
    if let Some(parts) = content.as_array() {
        return parts
            .iter()
            .filter_map(|part| part["text"].as_str())
            .collect::<Vec<_>>()
            .join("\n");
    }
    content["text"].as_str().unwrap_or_default().to_string()
}
