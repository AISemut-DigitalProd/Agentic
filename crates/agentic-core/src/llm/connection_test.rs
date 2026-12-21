use std::time::Duration;

use serde_json::json;

use super::client::{ChatRequest, LlmClient};
use super::model_spec::ModelSpec;
use super::resolve::{configured_models, resolve_models};
use super::switch_mode::SwitchMode;
use super::transport::CONNECT_TIMEOUT;
use crate::ui_text::{CONNECTION_TIMEOUT_ERROR, NO_MODELS_ERROR};

pub const CONNECTION_TEST_TIMEOUT: Duration = Duration::from_secs(20);
const CONNECTION_TEST_PROMPT: &str = "Reply with a single word: ok";

pub async fn test_connection(model: ModelSpec, timeout: Duration) -> Result<String, String> {
    tokio::time::timeout(timeout, request_reply(model))
        .await
        .unwrap_or_else(|_| Err(CONNECTION_TIMEOUT_ERROR.to_string()))
}

async fn request_reply(model: ModelSpec) -> Result<String, String> {
    let configured = configured_models(vec![model]).map_err(str::to_string)?;
    let http = reqwest::Client::builder()
        .connect_timeout(CONNECT_TIMEOUT)
        .build()
        .map_err(|error| error.to_string())?;
    let models = resolve_models(&http, configured).await;
    if models.is_empty() {
        return Err(NO_MODELS_ERROR.to_string());
    }
    let request = ChatRequest {
        models,
        mode: SwitchMode::Priority,
        messages: vec![json!({"role": "user", "content": CONNECTION_TEST_PROMPT})],
        ..ChatRequest::default()
    };
    let reply = LlmClient::new(http).chat(request).await?;
    Ok(reply.model)
}
