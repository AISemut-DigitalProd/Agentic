use serde_json::Value;

use super::chat_reply::ChatReply;
use super::client::{ChatRequest, LlmClient};
use super::effort_ladder::{effort_ladder, reasoning_char_limit};
use super::error_kind::{ErrorKind, LlmError};
use super::model_spec::ModelSpec;
use super::payload::build_payload_with_effort;
use super::reasoning::reasoning_effort;
use super::stream_reader::{ChunkSink, StreamFailure};
use super::transport::send_stream;

const DEFAULT_EFFORT_LABEL: &str = "default";
const ATTEMPT_SEPARATOR: &str = "; ";

pub(super) async fn stream_with_ladder(
    client: &LlmClient,
    request: &ChatRequest,
    spec: &ModelSpec,
    tools: &[Value],
    sink: &mut ChunkSink<'_>,
) -> Result<ChatReply, LlmError> {
    let mut attempts = Vec::new();
    for effort in effort_ladder(reasoning_effort(spec, request.global_effort)) {
        let failure = match stream_once(client, request, spec, tools, effort, sink).await {
            Ok(reply) => return Ok(reply),
            Err(failure) => failure,
        };
        if !failure.retry_lower_effort {
            return Err(with_earlier_attempts(attempts, failure.error));
        }
        attempts.push(describe_attempt(effort, &failure.error));
    }
    Err(LlmError::new(
        attempts.join(ATTEMPT_SEPARATOR),
        ErrorKind::Transient,
    ))
}

async fn stream_once(
    client: &LlmClient,
    request: &ChatRequest,
    spec: &ModelSpec,
    tools: &[Value],
    effort: Option<&'static str>,
    sink: &mut ChunkSink<'_>,
) -> Result<ChatReply, StreamFailure> {
    let payload = build_payload_with_effort(spec, &request.messages, tools, true, effort);
    let _permit = client.slots.acquire(&spec.base_url).await;
    send_stream(
        &client.http,
        spec,
        &payload,
        reasoning_char_limit(effort),
        sink,
    )
    .await
}

fn describe_attempt(effort: Option<&str>, error: &LlmError) -> String {
    format!(
        "effort={}: {}",
        effort.unwrap_or(DEFAULT_EFFORT_LABEL),
        error.message
    )
}

fn with_earlier_attempts(mut attempts: Vec<String>, error: LlmError) -> LlmError {
    if attempts.is_empty() {
        return error;
    }
    attempts.push(error.message);
    LlmError::new(attempts.join(ATTEMPT_SEPARATOR), error.kind).with_reset_after(error.reset_after)
}
