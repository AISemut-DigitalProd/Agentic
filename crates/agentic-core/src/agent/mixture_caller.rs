use std::sync::{Arc, Mutex, PoisonError};

use serde_json::Value;
use tokio::runtime::Handle;

use super::reply_slot::{ReplySlot, fill_slot};
use crate::llm::{
    ChatReply, ChatRequest, LlmClient, MixtureCaller, MixtureConfig, MixtureStage, run_mixture,
};
use crate::settings::priority_first;

struct BridgeCaller {
    client: Arc<LlmClient>,
    template: ChatRequest,
}

impl MixtureCaller for BridgeCaller {
    async fn call(&self, label: &str, messages: Vec<Value>) -> Result<String, String> {
        let mut request = ChatRequest {
            messages,
            tools: Vec::new(),
            ..self.template.clone()
        };
        let (models, priority_count) =
            priority_first(std::mem::take(&mut request.models), &[label.to_string()]);
        request.models = models;
        request.priority_count = priority_count;
        self.client.chat(request).await.map(|reply| reply.content)
    }
}

#[derive(Clone, Default)]
pub(super) struct MixtureHandle {
    config: Arc<Mutex<MixtureConfig>>,
}

impl MixtureHandle {
    pub(super) fn set(&self, config: MixtureConfig) {
        *self.config.lock().unwrap_or_else(PoisonError::into_inner) = config;
    }

    pub(super) fn spawn(
        &self,
        runtime: &Handle,
        client: &Arc<LlmClient>,
        template: &ChatRequest,
        stage: MixtureStage,
        messages: Vec<Value>,
        sink: ReplySlot,
    ) -> bool {
        let config = self
            .config
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone();
        if !config.is_active() {
            return false;
        }
        let caller = BridgeCaller {
            client: Arc::clone(client),
            template: template.clone(),
        };
        runtime.spawn(async move {
            let merged = run_mixture(&caller, &config, stage, messages).await;
            fill_slot(
                &sink,
                merged.map(|content| ChatReply {
                    content,
                    ..ChatReply::default()
                }),
            );
        });
        true
    }
}
