use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use serde_json::Value;

use super::breaker::CircuitBreaker;
use super::chat_reply::ChatReply;
use super::chunk::Chunk;
use super::endpoint_slots::EndpointSlots;
use super::failover;
use super::model_spec::ModelSpec;
use super::switch_mode::{RoundRobinCursor, SwitchMode};

pub const NO_MODELS_ERROR: &str = "No AI models configured. Open Settings → AI models.";

#[derive(Debug, Clone, Default)]
pub struct ChatRequest {
    pub models: Vec<ModelSpec>,
    pub priority_count: usize,
    pub mode: SwitchMode,
    pub messages: Vec<Value>,
    pub tools: Vec<Value>,
    pub auxiliary_label: String,
    pub global_effort: Option<&'static str>,
}

#[derive(Debug)]
pub struct LlmClient {
    pub(super) http: reqwest::Client,
    pub(super) breaker: Arc<Mutex<CircuitBreaker>>,
    pub(super) cursor: RoundRobinCursor,
    pub(super) slots: EndpointSlots,
}

impl LlmClient {
    pub fn new(http: reqwest::Client) -> Self {
        Self {
            http,
            breaker: Arc::new(Mutex::new(CircuitBreaker::new())),
            cursor: RoundRobinCursor::default(),
            slots: EndpointSlots::new(),
        }
    }

    pub async fn chat_stream(
        &self,
        request: ChatRequest,
        on_chunk: impl FnMut(Chunk) + Send,
    ) -> Result<ChatReply, String> {
        let mut on_chunk = on_chunk;
        failover::run(self, &request, Some(&mut on_chunk)).await
    }

    pub async fn chat(&self, request: ChatRequest) -> Result<ChatReply, String> {
        failover::run(self, &request, None).await
    }

    pub fn slots(&self) -> &EndpointSlots {
        &self.slots
    }

    pub(super) fn breaker(&self) -> MutexGuard<'_, CircuitBreaker> {
        self.breaker.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
