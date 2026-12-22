use std::collections::HashSet;
use std::future::Future;
use std::sync::{Arc, Mutex, PoisonError};

use serde_json::Value;
use tokio::runtime::Handle;

use super::mixture_caller::MixtureHandle;
use super::ports::LlmPort;
use super::reply_slot::{ReplySlot, fill_slot};
use super::stream_buffer::StreamSink;
use crate::llm::{
    ChatRequest, LlmClient, MixtureConfig, MixtureStage, ModelHints, apply_model_hints,
};
use crate::settings::priority_first;
use crate::tools::visible_tools;

#[derive(Clone)]
pub struct LlmBridge {
    client: Arc<LlmClient>,
    runtime: Handle,
    request_template: ChatRequest,
    stream_sink: StreamSink,
    hints: Arc<Mutex<ModelHints>>,
    preferred: Arc<Mutex<Vec<String>>>,
    loaded_tools: Arc<Mutex<HashSet<String>>>,
    mixture: MixtureHandle,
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
            mixture: MixtureHandle::default(),
        }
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

    fn summary_request(&self, messages: Vec<Value>) -> ChatRequest {
        let mut request = ChatRequest {
            messages,
            tools: Vec::new(),
            ..self.request_template.clone()
        };
        let cheap = request.auxiliary_label.trim().to_string();
        if !cheap.is_empty() {
            let (models, priority_count) =
                priority_first(std::mem::take(&mut request.models), &[cheap]);
            request.models = models;
            request.priority_count = priority_count;
        }
        request
    }

    fn side_request(&self, messages: Vec<Value>) -> ChatRequest {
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
        request.tools = visible_tools(&request.tools, &loaded);
        drop(loaded);
        let hints = self.hints.lock().unwrap_or_else(PoisonError::into_inner);
        apply_model_hints(&mut request, &hints);
        drop(hints);
        async move {
            let result = client
                .chat_stream(request, |chunk| {
                    stream
                        .lock()
                        .unwrap_or_else(PoisonError::into_inner)
                        .push(chunk);
                })
                .await;
            fill_slot(&sink, result);
        }
    }
}

impl LlmPort for LlmBridge {
    fn start(&self, messages: Vec<Value>, sink: ReplySlot) {
        self.runtime.spawn(self.run(messages, sink));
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

    fn summarize(&self, messages: Vec<Value>, sink: ReplySlot) -> bool {
        let client = Arc::clone(&self.client);
        let request = self.summary_request(messages);
        self.runtime.spawn(async move {
            fill_slot(&sink, client.chat(request).await);
        });
        true
    }

    fn ask_side(&self, messages: Vec<Value>, sink: ReplySlot) -> bool {
        let client = Arc::clone(&self.client);
        let request = self.side_request(messages);
        self.runtime.spawn(async move {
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
}
