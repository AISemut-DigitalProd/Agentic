use std::collections::HashSet;
use std::future::Future;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};

use serde_json::Value;
use tokio::runtime::Handle;

use super::llm_inflight::InFlightRequests;
use super::mixture_caller::MixtureHandle;
use super::plan_mode::plan_mode_tools;
use super::reply_slot::{ReplySlot, fill_slot};
use super::saving_route::SavingHandle;
use super::stream_buffer::StreamSink;
use crate::llm::{
    ChatRequest, LlmClient, MixtureConfig, ModelHints, ModelSpec, SavingPolicy, SavingsReport,
    SavingsTracker, apply_model_hints,
};
use crate::settings::{cheap_model_first, priority_first};
use crate::tools::visible_tools;

#[derive(Clone)]
pub struct LlmBridge {
    pub(super) client: Arc<LlmClient>,
    pub(super) runtime: Handle,
    pub(super) request_template: ChatRequest,
    pub(super) stream_sink: StreamSink,
    pub(super) hints: Arc<Mutex<ModelHints>>,
    preferred: Arc<Mutex<Vec<String>>>,
    pub(super) loaded_tools: Arc<Mutex<HashSet<String>>>,
    pub(super) plan_mode: Arc<AtomicBool>,
    pub(super) mixture: MixtureHandle,
    saving: SavingHandle,
    pub(super) in_flight: InFlightRequests,
}

impl LlmBridge {
    pub fn new(client: Arc<LlmClient>, runtime: Handle, request_template: ChatRequest) -> Self {
        Self {
            client,
            runtime,
            request_template,
            stream_sink: StreamSink::default(),
            hints: Arc::default(),
            preferred: Arc::default(),
            loaded_tools: Arc::default(),
            plan_mode: Arc::default(),
            mixture: MixtureHandle::default(),
            saving: SavingHandle::default(),
            in_flight: InFlightRequests::default(),
        }
    }

    pub fn with_savings_tracker(mut self, tracker: SavingsTracker) -> Self {
        self.saving = SavingHandle::with_tracker(tracker);
        self
    }

    pub fn set_saving_policy(&self, policy: SavingPolicy) {
        self.saving.set_policy(policy);
    }

    pub fn savings_report(&self) -> SavingsReport {
        self.saving.report()
    }

    pub fn client(&self) -> &Arc<LlmClient> {
        &self.client
    }

    pub fn set_mixture_config(&self, config: MixtureConfig) {
        self.mixture.set(config);
    }

    pub fn stream_sink(&self) -> StreamSink {
        Arc::clone(&self.stream_sink)
    }

    pub fn runtime(&self) -> &Handle {
        &self.runtime
    }

    pub fn set_preferred_models(&self, labels: Vec<String>) {
        *self
            .preferred
            .lock()
            .unwrap_or_else(PoisonError::into_inner) = labels;
    }

    fn prefer_models(&self, request: &mut ChatRequest) {
        let preferred = self
            .preferred
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        if preferred.is_empty() {
            return;
        }
        let (models, priority_count) =
            priority_first(std::mem::take(&mut request.models), &preferred);
        request.models = models;
        request.priority_count = priority_count;
    }

    pub(super) fn free_tier_only(&self) -> bool {
        let models = &self.request_template.models;
        !models.is_empty() && models.iter().all(ModelSpec::is_free_tier)
    }

    pub(super) fn summary_request(&self, messages: Vec<Value>) -> ChatRequest {
        cheap_model_first(ChatRequest {
            messages,
            tools: Vec::new(),
            ..self.request_template.clone()
        })
    }

    pub(super) fn side_request(&self, messages: Vec<Value>) -> ChatRequest {
        let mut request = ChatRequest {
            messages,
            tools: Vec::new(),
            ..self.request_template.clone()
        };
        self.prefer_models(&mut request);
        let hints = self.hints.lock().unwrap_or_else(PoisonError::into_inner);
        apply_model_hints(&mut request, &hints);
        request
    }

    pub fn run(&self, messages: Vec<Value>, sink: ReplySlot) -> impl Future<Output = ()> + use<> {
        let client = Arc::clone(&self.client);
        let stream = self.stream_sink();
        let mut request = ChatRequest {
            messages,
            ..self.request_template.clone()
        };
        self.prefer_models(&mut request);
        let loaded = self
            .loaded_tools
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        if self.plan_mode.load(Ordering::SeqCst) {
            request.tools = plan_mode_tools(&request.tools);
        }
        request.tools = visible_tools(&request.tools, &loaded);
        drop(loaded);
        let hints = self.hints.lock().unwrap_or_else(PoisonError::into_inner);
        apply_model_hints(&mut request, &hints);
        drop(hints);
        let route = self.saving.route(&mut request);
        let saving = self.saving.clone();
        async move {
            let result = client
                .chat_stream(request, |chunk| {
                    stream
                        .lock()
                        .unwrap_or_else(PoisonError::into_inner)
                        .push(chunk);
                })
                .await;
            if let (Some(route), Ok(reply)) = (&route, &result) {
                saving.record(route, reply);
            }
            fill_slot(&sink, result);
        }
    }
}
