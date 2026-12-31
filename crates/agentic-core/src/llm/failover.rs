use std::time::Instant;

use serde_json::Value;

use super::attempt_order::build_attempt_order;
use super::chat_reply::ChatReply;
use super::chunk::Chunk;
use super::client::{ChatRequest, LlmClient, NO_MODELS_ERROR};
use super::effort_stream::stream_with_ladder;
use super::entitlement::is_entitlement_rejection;
use super::error_kind::{ErrorKind, LlmError};
use super::failure_log::report_failure;
use super::key_rotation::{KeyFailure, classify_key_failure, lease_key, settle_key};
use super::model_spec::ModelSpec;
use super::payload::build_payload;
use super::reply_scrub::scrub_reply;
use super::route::route_models;
use super::stream_reader::ChunkSink;
use super::text_mode::text_mode_request;
use super::transport::send_once;
use super::usage_counts::fill_missing_usage;
use crate::cli_agents::{is_cli_base_url, run_cli_chat};

const ALL_FAILED_PREFIX: &str = "All models failed — ";
const FAILURE_SEPARATOR: &str = " | ";

pub(super) async fn run(
    client: &LlmClient,
    request: &ChatRequest,
    mut sink: Option<&mut ChunkSink<'_>>,
) -> Result<ChatReply, String> {
    if request.models.is_empty() {
        return Err(NO_MODELS_ERROR.to_string());
    }
    let routed = route_models(&request.models, &request.messages, &request.auxiliary_label);
    let order = build_attempt_order(
        &routed,
        request.priority_count,
        request.mode,
        &client.breaker(),
        &client.cursor,
        Instant::now(),
    );
    let streaming = sink.is_some();
    let mut failures = Vec::new();
    for index in order {
        let spec = &routed[index];
        let result = try_model(client, request, spec, sink.as_deref_mut()).await;
        let error = match result {
            Ok(mut reply) => {
                client.breaker().record_success(&spec.key());
                fill_missing_usage(&mut reply, &request.messages);
                client.record_usage(spec, &reply);
                return Ok(reply);
            }
            Err(error) => error,
        };
        record_failure(client, spec, &error);
        let line = format!("{}: {}", spec.label, error.message);
        if error.kind == ErrorKind::BadRequest {
            return Err(report_failure(request, streaming, &line));
        }
        failures.push(line);
    }
    let summary = format!("{ALL_FAILED_PREFIX}{}", failures.join(FAILURE_SEPARATOR));
    Err(report_failure(request, streaming, &summary))
}

async fn try_model(
    client: &LlmClient,
    request: &ChatRequest,
    spec: &ModelSpec,
    mut sink: Option<&mut ChunkSink<'_>>,
) -> Result<ChatReply, LlmError> {
    let Some(pool) = client.pool_for(spec) else {
        return try_with_key(client, request, spec, sink).await;
    };
    loop {
        let lease = lease_key(&pool)?;
        let keyed = ModelSpec {
            api_key: lease.secret,
            ..spec.clone()
        };
        let result = try_with_key(client, request, &keyed, sink.as_deref_mut()).await;
        if !settle_key(&pool, lease.index, &result) {
            return result;
        }
    }
}

async fn try_with_key(
    client: &LlmClient,
    request: &ChatRequest,
    spec: &ModelSpec,
    mut sink: Option<&mut ChunkSink<'_>>,
) -> Result<ChatReply, LlmError> {
    if is_cli_base_url(&spec.base_url) {
        return try_cli_model(request, spec, sink).await;
    }
    let key = spec.key();
    let try_tools = !request.tools.is_empty() && client.breaker().supports_tools(&key);
    let mut result = attempt(client, request, spec, try_tools, sink.as_deref_mut()).await;
    if matches!(&result, Err(error) if error.kind == ErrorKind::ToolsUnsupported) {
        client.breaker().mark_tools_unsupported(&key);
        result = attempt(client, request, spec, false, sink.as_deref_mut()).await;
    }
    let Some(sink) = sink else {
        return result.map(|reply| with_native_flag(reply, try_tools));
    };
    if !result
        .as_ref()
        .err()
        .is_some_and(worth_replaying_without_stream)
    {
        return result.map(|reply| with_native_flag(reply, try_tools));
    }
    let fallback_tools = !request.tools.is_empty() && client.breaker().supports_tools(&key);
    match attempt(client, request, spec, fallback_tools, None).await {
        Ok(reply) => {
            if !reply.content.trim().is_empty() {
                sink(Chunk::Content(reply.content.clone()));
            }
            Ok(with_native_flag(reply, fallback_tools))
        }
        Err(_) => result,
    }
}

async fn try_cli_model(
    request: &ChatRequest,
    spec: &ModelSpec,
    sink: Option<&mut ChunkSink<'_>>,
) -> Result<ChatReply, LlmError> {
    let cli_spec = spec.clone();
    let messages = text_mode_request(request, false)
        .map_or_else(|| request.messages.clone(), |text| text.messages);
    let mut reply =
        tokio::task::spawn_blocking(move || run_cli_chat(&cli_spec, &messages, &mut |_: Chunk| {}))
            .await
            .map_err(|error| LlmError::new(error.to_string(), ErrorKind::Transient))??;
    scrub_reply(&mut reply);
    if let Some(sink) = sink
        && !reply.content.trim().is_empty()
    {
        sink(Chunk::Content(reply.content.clone()));
    }
    Ok(reply)
}

async fn attempt(
    client: &LlmClient,
    request: &ChatRequest,
    spec: &ModelSpec,
    with_tools: bool,
    sink: Option<&mut ChunkSink<'_>>,
) -> Result<ChatReply, LlmError> {
    let tools: &[Value] = if with_tools { &request.tools } else { &[] };
    let text_request = text_mode_request(request, with_tools);
    let request = text_request.as_ref().unwrap_or(request);
    if let Some(sink) = sink {
        return stream_with_ladder(client, request, spec, tools, sink).await;
    }
    let payload = build_payload(spec, &request.messages, tools, false, request.global_effort);
    let _permit = client.slots.acquire(&spec.base_url).await;
    send_once(&client.http, spec, &payload).await
}

fn with_native_flag(reply: ChatReply, sent_tools: bool) -> ChatReply {
    let used_native_tools = sent_tools && !reply.tool_calls.is_empty();
    ChatReply {
        used_native_tools,
        ..reply
    }
}

fn record_failure(client: &LlmClient, spec: &ModelSpec, error: &LlmError) {
    let key = spec.key();
    let mut breaker = client.breaker();
    breaker.record_failure_with_reset(&key, error.kind, Instant::now(), error.reset_after);
    if is_entitlement_rejection(&error.message) {
        breaker.mark_rejected(&key);
    }
}

fn worth_replaying_without_stream(error: &LlmError) -> bool {
    error.kind != ErrorKind::ContextLimit && classify_key_failure(error) == KeyFailure::Other
}
