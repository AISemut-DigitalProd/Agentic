use std::sync::Arc;
use std::sync::mpsc;
use std::time::Duration;

use serde_json::json;
use tokio::runtime::Handle;

use super::smart::ApprovalJudge;
use crate::llm::{ChatRequest, LlmClient};
use crate::settings::cheap_model_first;

pub const JUDGE_TIMEOUT: Duration = Duration::from_secs(30);
const JUDGE_TIMEOUT_ERROR: &str = "approval judge timed out";
const JUDGE_CLOSED_ERROR: &str = "approval judge stopped before answering";

pub struct ModelJudge {
    client: Arc<LlmClient>,
    runtime: Handle,
    template: ChatRequest,
}

impl ModelJudge {
    pub fn new(client: Arc<LlmClient>, runtime: Handle, template: ChatRequest) -> Self {
        Self {
            client,
            runtime,
            template,
        }
    }

    fn request(&self, system_prompt: &str, user_prompt: &str) -> ChatRequest {
        let messages = vec![
            json!({"role": "system", "content": system_prompt}),
            json!({"role": "user", "content": user_prompt}),
        ];
        cheap_model_first(ChatRequest {
            messages,
            tools: Vec::new(),
            ..self.template.clone()
        })
    }
}

impl ApprovalJudge for ModelJudge {
    fn judge(&self, system_prompt: &str, user_prompt: &str) -> Result<String, String> {
        let client = Arc::clone(&self.client);
        let request = self.request(system_prompt, user_prompt);
        let (sender, receiver) = mpsc::channel();
        self.runtime.spawn(async move {
            let _ = sender.send(client.chat(request).await.map(|reply| reply.content));
        });
        match receiver.recv_timeout(JUDGE_TIMEOUT) {
            Ok(answer) => answer,
            Err(mpsc::RecvTimeoutError::Timeout) => Err(JUDGE_TIMEOUT_ERROR.into()),
            Err(mpsc::RecvTimeoutError::Disconnected) => Err(JUDGE_CLOSED_ERROR.into()),
        }
    }
}
