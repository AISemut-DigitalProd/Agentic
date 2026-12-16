use std::time::Duration;

use futures_util::StreamExt;
use serde_json::Value;

use super::chat_reply::ChatReply;
use super::chunk::Chunk;
use super::completion_parse::{http_error, parse_completion};
use super::error_kind::LlmError;
use super::model_spec::ModelSpec;
use super::sse_accumulator::SseAccumulator;

pub const REQUEST_TIMEOUT: Duration = Duration::from_secs(120);
const CHAT_COMPLETIONS_PATH: &str = "/chat/completions";
const EVENT_STREAM: &str = "text/event-stream";
const TRANSPORT_ERROR_STATUS: u16 = 0;
const LINE_BREAK: u8 = b'\n';

pub type ChunkSink<'a> = dyn FnMut(Chunk) + Send + 'a;

pub async fn send_stream(
    http: &reqwest::Client,
    spec: &ModelSpec,
    payload: &Value,
    on_chunk: &mut ChunkSink<'_>,
) -> Result<ChatReply, LlmError> {
    let response = post(http, spec, payload)
        .header(reqwest::header::ACCEPT, EVENT_STREAM)
        .send()
        .await
        .map_err(transport_error)?;
    let status = response.status();
    if !status.is_success() {
        let body = response.text().await.unwrap_or_default();
        return Err(http_error(status.as_u16(), &body));
    }
    let mut accumulator = SseAccumulator::new(spec.label.clone());
    let mut pending = Vec::new();
    let mut transport_ok = true;
    let mut body = response.bytes_stream();
    while let Some(piece) = body.next().await {
        let Ok(bytes) = piece else {
            transport_ok = false;
            break;
        };
        pending.extend_from_slice(&bytes);
        while let Some(position) = pending.iter().position(|&byte| byte == LINE_BREAK) {
            let line: Vec<u8> = pending.drain(..=position).collect();
            feed(&mut accumulator, &line, on_chunk)?;
        }
    }
    feed(&mut accumulator, &pending, on_chunk)?;
    accumulator.finish(transport_ok)
}

pub async fn send_once(
    http: &reqwest::Client,
    spec: &ModelSpec,
    payload: &Value,
) -> Result<ChatReply, LlmError> {
    let response = post(http, spec, payload)
        .send()
        .await
        .map_err(transport_error)?;
    let status = response.status().as_u16();
    let body = response.text().await.map_err(transport_error)?;
    parse_completion(status, &body, &spec.label)
}

fn post(http: &reqwest::Client, spec: &ModelSpec, payload: &Value) -> reqwest::RequestBuilder {
    let url = format!(
        "{}{CHAT_COMPLETIONS_PATH}",
        spec.base_url.trim_end_matches('/')
    );
    let request = http.post(url).timeout(REQUEST_TIMEOUT).json(payload);
    if spec.api_key.is_empty() {
        return request;
    }
    request.bearer_auth(&spec.api_key)
}

fn feed(
    accumulator: &mut SseAccumulator,
    line: &[u8],
    on_chunk: &mut ChunkSink<'_>,
) -> Result<(), LlmError> {
    let text = String::from_utf8_lossy(line);
    for chunk in accumulator.feed_line(&text)? {
        on_chunk(chunk);
    }
    Ok(())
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
