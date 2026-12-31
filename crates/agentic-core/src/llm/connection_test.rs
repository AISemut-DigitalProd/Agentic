use std::time::Duration;

use serde_json::{Value, json};

use super::chat_reply::ChatReply;
use super::client::{ChatRequest, LlmClient};
use super::error_kind::{ErrorKind, classify_error, is_quota_exhausted, is_rate_limit_error};
use super::model_spec::ModelSpec;
use super::resolve::{configured_models, resolve_models};
use super::switch_mode::SwitchMode;
use super::transport::CONNECT_TIMEOUT;
use crate::ui_text::{
    CONNECTION_AUTH_HINT, CONNECTION_QUOTA_HINT, CONNECTION_RATE_LIMIT_HINT,
    CONNECTION_TIMEOUT_ERROR, NO_MODELS_ERROR,
};

pub const CONNECTION_TEST_TIMEOUT: Duration = Duration::from_secs(20);
const CONNECTION_TEST_PROMPT: &str = "Reply with a single word: ok";
const HTTP_ERROR_PREFIX: &str = "HTTP ";

pub async fn test_connection(model: ModelSpec, timeout: Duration) -> Result<String, String> {
    tokio::time::timeout(timeout, request_reply(model))
        .await
        .unwrap_or_else(|_| Err(CONNECTION_TIMEOUT_ERROR.to_string()))
}

async fn request_reply(model: ModelSpec) -> Result<String, String> {
    let messages = vec![json!({"role": "user", "content": CONNECTION_TEST_PROMPT})];
    let reply = probe_chat(model, messages, Vec::new()).await?;
    Ok(reply.model)
}

pub(super) async fn probe_chat(
    model: ModelSpec,
    messages: Vec<Value>,
    tools: Vec<Value>,
) -> Result<ChatReply, String> {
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
        messages,
        tools,
        ..ChatRequest::default()
    };
    LlmClient::new(http).chat(request).await
}

pub fn connection_failure_hint(error: &str) -> Option<&'static str> {
    if is_quota_exhausted(error) {
        return Some(CONNECTION_QUOTA_HINT);
    }
    if is_rate_limit_error(error) {
        return Some(CONNECTION_RATE_LIMIT_HINT);
    }
    let status = http_status(error).unwrap_or_default();
    (classify_error(status, error) == ErrorKind::PermanentModel).then_some(CONNECTION_AUTH_HINT)
}

fn http_status(error: &str) -> Option<u16> {
    let digits: String = error
        .strip_prefix(HTTP_ERROR_PREFIX)?
        .chars()
        .take_while(char::is_ascii_digit)
        .collect();
    digits.parse().ok()
}
