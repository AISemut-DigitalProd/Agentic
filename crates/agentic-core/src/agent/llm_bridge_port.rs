use std::collections::HashSet;
use std::sync::atomic::Ordering;
use std::sync::{Arc, PoisonError};

use serde_json::Value;

use super::llm_bridge::LlmBridge;
use super::ports::LlmPort;
use super::reply_slot::{ReplySlot, fill_slot};
use crate::llm::{MixtureStage, ModelHints, SwitchMode};

impl LlmPort for LlmBridge {
    fn start(&self, messages: Vec<Value>, sink: ReplySlot) {
        self.in_flight
            .spawn(&self.runtime, self.run(messages, sink));
    }

    fn cancel_in_flight(&self) {
        self.in_flight.abort_all();
        self.stream_sink
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clear();
    }

    fn begin_step(&self, _step: u32) {
        self.stream_sink
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clear();
    }

    fn set_model_hints(&self, hints: ModelHints) {
        *self.hints.lock().unwrap_or_else(PoisonError::into_inner) = hints;
    }

    fn has_fallback(&self, skip: &[String]) -> bool {
        self.request_template
            .models
            .iter()
            .any(|model| !skip.contains(&model.label))
    }

    fn rotates_models(&self) -> bool {
        self.request_template.mode == SwitchMode::RoundRobin
    }

    fn context_window_tokens(&self) -> u32 {
        self.request_template
            .models
            .iter()
            .map(|model| model.context_tokens)
            .min()
            .unwrap_or(0)
    }

    fn summarize(&self, messages: Vec<Value>, sink: ReplySlot) -> bool {
        if self.free_tier_only() {
            return false;
        }
        let client = Arc::clone(&self.client);
        let request = self.summary_request(messages);
        self.in_flight.spawn(&self.runtime, async move {
            fill_slot(&sink, client.chat(request).await);
        });
        true
    }

    fn ask_side(&self, messages: Vec<Value>, sink: ReplySlot) -> bool {
        let client = Arc::clone(&self.client);
        let request = self.side_request(messages);
        self.in_flight.spawn(&self.runtime, async move {
            fill_slot(&sink, client.chat(request).await);
        });
        true
    }

    fn mixture(&self, stage: MixtureStage, messages: Vec<Value>, sink: ReplySlot) -> bool {
        self.mixture.spawn(
            &self.runtime,
            &self.client,
            &self.request_template,
            stage,
            messages,
            sink,
        )
    }

    fn set_loaded_tools(&self, names: HashSet<String>) {
        *self
            .loaded_tools
            .lock()
            .unwrap_or_else(PoisonError::into_inner) = names;
    }

    fn set_plan_mode(&self, enabled: bool) {
        self.plan_mode.store(enabled, Ordering::SeqCst);
    }
}
