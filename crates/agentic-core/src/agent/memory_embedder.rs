use std::sync::mpsc::Sender;
use std::time::Instant;

use tokio::runtime::Handle;

use super::completion::{ActionOutcome, CompletionEvent};
use super::observation_event::Observation;
use super::ports::{ActionExecutor, AgentUi, LlmPort};
use super::runtime::AgentRuntime;
use crate::memory::{EmbeddingConfig, MemoryTarget};

#[derive(Clone)]
pub struct MemoryEmbedder {
    pub http: reqwest::Client,
    pub config: EmbeddingConfig,
    pub handle: Handle,
    pub completions: Sender<CompletionEvent>,
}

impl<E: ActionExecutor, L: LlmPort, U: AgentUi> AgentRuntime<E, L, U> {
    pub fn with_memory_embedder(mut self, embedder: MemoryEmbedder) -> Self {
        self.embedder = Some(embedder);
        self
    }

    pub(super) fn add_memory_async(
        &self,
        target: MemoryTarget,
        text: &str,
        reply: impl FnOnce(Result<String, String>) -> String + Send + 'static,
    ) -> Option<ActionOutcome> {
        let embedder = self.embedder.clone()?;
        let memory = self.memory.clone()?;
        let text = text.to_string();
        embedder.handle.clone().spawn(async move {
            let result = memory
                .add_deduped(&embedder.http, &embedder.config, target, &text)
                .await;
            let observation = Observation::new(reply(result), Instant::now());
            let _ = embedder
                .completions
                .send(CompletionEvent::Observation(observation));
        });
        Some(ActionOutcome::Async)
    }
}
