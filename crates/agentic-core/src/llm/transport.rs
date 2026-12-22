use std::time::Duration;

use serde_json::Value;

use super::chat_reply::ChatReply;
use super::completion_parse::{http_error, parse_completion};
use super::error_kind::LlmError;
use super::model_spec::ModelSpec;
use super::rate_limit::reset_after_from_headers;
use super::stream_reader::{ChunkSink, STREAM_IDLE_TIMEOUT, StreamFailure, read_stream};

pub const REQUEST_TIMEOUT: Duration = Duration::from_secs(120);
pub const CONNECT_TIMEOUT: Duration = Duration::from_secs(20);
const STREAM_TIMEOUT: Duration = Duration::from_secs(600);
const ONCE_TIMEOUT: Duration = Duration::from_secs(300);
const CHAT_COMPLETIONS_PATH: &str = "/chat/completions";
const EVENT_STREAM: &str = "text/event-stream";
const TRANSPORT_ERROR_STATUS: u16 = 0;

pub async fn send_stream(
    http: &reqwest::Client,
    spec: &ModelSpec,
    payload: &Value,
    reasoning_limit: Option<usize>,
    on_chunk: &mut ChunkSink<'_>,
) -> Result<ChatReply, StreamFailure> {
    let response = post(http, spec, payload, STREAM_TIMEOUT)
        .header(reqwest::header::ACCEPT, EVENT_STREAM)
        .send()
        .await
        .map_err(transport_error)?;
    let status = response.status();
    if !status.is_success() {
        let reset_after = reset_after_from_headers(&header_pairs(response.headers()));
        let body = response.text().await.unwrap_or_default();
        return Err(http_error(status.as_u16(), &body)
            .with_reset_after(reset_after)
            .into());
    }
    read_stream(
        response,
        spec.label.clone(),
        reasoning_limit,
        STREAM_IDLE_TIMEOUT,
        on_chunk,
    )
    .await
}

pub async fn send_once(
    http: &reqwest::Client,
    spec: &ModelSpec,
    payload: &Value,
) -> Result<ChatReply, LlmError> {
    let response = post(http, spec, payload, ONCE_TIMEOUT)
        .send()
        .await
        .map_err(transport_error)?;
    let status = response.status().as_u16();
    let reset_after = reset_after_from_headers(&header_pairs(response.headers()));
    let body = response.text().await.map_err(transport_error)?;
    parse_completion(status, &body, &spec.label)
        .map_err(|error| error.with_reset_after(reset_after))
}

fn header_pairs(headers: &reqwest::header::HeaderMap) -> Vec<(String, String)> {
    headers
        .iter()
        .filter_map(|(name, value)| Some((name.to_string(), value.to_str().ok()?.to_string())))
        .collect()
}

fn post(
    http: &reqwest::Client,
    spec: &ModelSpec,
    payload: &Value,
    timeout: Duration,
) -> reqwest::RequestBuilder {
    let url = format!(
        "{}{CHAT_COMPLETIONS_PATH}",
        spec.base_url.trim_end_matches('/')
    );
    let request = http.post(url).timeout(timeout).json(payload);
    if spec.api_key.is_empty() {
        return request;
    }
    request.bearer_auth(&spec.api_key)
}

fn transport_error(error: reqwest::Error) -> LlmError {
    let reason = if error.is_timeout() {
        "request timed out".to_string()
    } else if error.is_connect() {
        format!("connection failed: {}", error.without_url())
    } else {
        error.without_url().to_string()
    };
    LlmError::classified(TRANSPORT_ERROR_STATUS, reason)
}
