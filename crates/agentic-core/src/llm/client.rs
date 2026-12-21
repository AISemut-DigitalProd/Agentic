use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use serde_json::Value;

use super::breaker::CircuitBreaker;
use super::chat_reply::ChatReply;
use super::chunk::Chunk;
use super::endpoint_slots::EndpointSlots;
use super::failover;
use super::model_spec::ModelSpec;
use super::switch_mode::{RoundRobinCursor, SwitchMode};
use crate::usage::{TokenStats, estimate_tokens};

pub const NO_MODELS_ERROR: &str = "No AI models configured. Open Settings → AI models.";
pub const MODEL_NOT_CONFIGURED_ERROR: &str =
    "Model belum diatur. Atur URL model dan nama model di Settings.";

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
    pub(super) token_stats: TokenStats,
}

impl LlmClient {
    pub fn new(http: reqwest::Client) -> Self {
        Self {
            http,
            breaker: Arc::new(Mutex::new(CircuitBreaker::new())),
            cursor: RoundRobinCursor::default(),
            slots: EndpointSlots::new(),
            token_stats: TokenStats::default(),
        }
    }

    pub fn with_token_stats(mut self, token_stats: TokenStats) -> Self {
        self.token_stats = token_stats;
        self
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

    pub(super) fn record_usage(&self, spec: &ModelSpec, messages: &[Value], reply: &ChatReply) {
        let input = match reply.input_tokens {
            0 => estimate_tokens(&serde_json::to_string(messages).unwrap_or_default()),
            reported => reported,
        };
        let output = match reply.output_tokens {
            0 => estimate_tokens(&reply.content),
            reported => reported,
        };
        self.token_stats
            .record(&spec.label, input, output, reply.cached_tokens);
    }

    pub(super) fn breaker(&self) -> MutexGuard<'_, CircuitBreaker> {
        self.breaker.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
