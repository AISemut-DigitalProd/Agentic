use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use serde_json::Value;

use super::breaker::CircuitBreaker;
use super::chat_reply::ChatReply;
use super::chunk::Chunk;
use super::endpoint_slots::EndpointSlots;
use super::failover;
use super::key_pool_set::KeyPoolSet;
use super::key_rotation::SharedKeyPool;
use super::model_spec::ModelSpec;
use super::switch_mode::{RoundRobinCursor, SwitchMode};
pub use crate::ui_text::{MODEL_NOT_CONFIGURED_ERROR, NO_MODELS_ERROR};
use crate::usage::TokenStats;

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
    pub(super) key_pools: KeyPoolSet,
}

impl LlmClient {
    pub fn new(http: reqwest::Client) -> Self {
        Self {
            http,
            breaker: Arc::new(Mutex::new(CircuitBreaker::new())),
            cursor: RoundRobinCursor::default(),
            slots: EndpointSlots::new(),
            token_stats: TokenStats::default(),
            key_pools: KeyPoolSet::default(),
        }
    }

    pub fn with_token_stats(mut self, token_stats: TokenStats) -> Self {
        self.token_stats = token_stats;
        self
    }

    pub fn with_key_pools(mut self, key_pools: KeyPoolSet) -> Self {
        self.key_pools = key_pools;
        self
    }

    pub fn key_pools(&self) -> &KeyPoolSet {
        &self.key_pools
    }

    pub(super) fn pool_for(&self, spec: &ModelSpec) -> Option<SharedKeyPool> {
        self.key_pools.pool(spec.display_label())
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

    pub(super) fn record_usage(&self, spec: &ModelSpec, reply: &ChatReply) {
        self.token_stats.record(
            &spec.label,
            reply.input_tokens,
            reply.output_tokens,
            reply.cached_tokens,
        );
    }

    pub(super) fn breaker(&self) -> MutexGuard<'_, CircuitBreaker> {
        self.breaker.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
