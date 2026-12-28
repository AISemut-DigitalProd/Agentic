mod llm_server;

use std::time::{Duration, Instant};

use agentic_core::llm::{Chunk, LlmClient};
use llm_server::{NAVIGATE_SSE, any_chat, model_on, request_for, sse_response, text_completion};
use serde_json::json;
use wiremock::matchers::body_partial_json;
use wiremock::{Mock, MockServer, ResponseTemplate};

const SLOW_REPLY: Duration = Duration::from_millis(300);
const UNREACHABLE_DEADLINE: Duration = Duration::from_secs(5);

fn client() -> LlmClient {
    LlmClient::new(reqwest::Client::new())
}

#[tokio::test]
async fn streams_tool_call_from_first_model() {
    let server = MockServer::start().await;
    any_chat()
        .respond_with(sse_response(NAVIGATE_SSE))
        .mount(&server)
        .await;
    let request = request_for(vec![model_on("A", &server)], true);
    let reply = client().chat_stream(request, |_| {}).await.unwrap();
    assert_eq!(reply.tool_calls[0].name, "navigate");
    assert!(reply.used_native_tools);
    assert_eq!(reply.model, "A");
}

#[tokio::test]
async fn unauthorized_model_is_skipped_and_breaker_opens() {
    let denied = MockServer::start().await;
    let healthy = MockServer::start().await;
    any_chat()
        .respond_with(
            ResponseTemplate::new(401)
                .set_body_json(json!({"error":{"message":"Invalid API Key"}})),
        )
        .expect(1)
        .mount(&denied)
        .await;
    any_chat()
        .respond_with(sse_response(NAVIGATE_SSE))
        .mount(&healthy)
        .await;
    let llm = client();
    let models = vec![model_on("A", &denied), model_on("B", &healthy)];
    let first = llm
        .chat_stream(request_for(models.clone(), true), |_| {})
        .await
        .unwrap();
    let second = llm
        .chat_stream(request_for(models, true), |_| {})
        .await
        .unwrap();
    assert_eq!((first.model.as_str(), second.model.as_str()), ("B", "B"));
}

#[tokio::test]
async fn tools_unsupported_retries_same_model_without_tools() {
    let server = MockServer::start().await;
    Mock::given(body_partial_json(json!({"tool_choice":"auto"})))
        .respond_with(
            ResponseTemplate::new(400)
                .set_body_json(json!({"error":{"message":"tools not supported"}})),
        )
        .with_priority(1)
        .mount(&server)
        .await;
    any_chat()
        .respond_with(sse_response(
            "data: {\"choices\":[{\"delta\":{\"content\":\"plain\"}}]}\n\ndata: [DONE]\n\n",
        ))
        .mount(&server)
        .await;
    let reply = client()
        .chat_stream(request_for(vec![model_on("A", &server)], true), |_| {})
        .await
        .unwrap();
    assert_eq!(reply.content, "plain");
    assert!(!reply.used_native_tools);
}

#[tokio::test]
async fn failed_stream_falls_back_to_non_stream_on_same_model() {
    let server = MockServer::start().await;
    Mock::given(body_partial_json(json!({"stream":true})))
        .respond_with(ResponseTemplate::new(500))
        .mount(&server)
        .await;
    Mock::given(body_partial_json(json!({"stream":false})))
        .respond_with(text_completion("hi"))
        .mount(&server)
        .await;
    let mut chunks = Vec::new();
    let request = request_for(vec![model_on("A", &server)], false);
    let reply = client()
        .chat_stream(request, |chunk| chunks.push(chunk))
        .await
        .unwrap();
    assert_eq!(reply.content, "hi");
    assert_eq!(chunks, vec![Chunk::Content("hi".into())]);
}

#[tokio::test]
async fn bad_request_stops_failover_immediately() {
    let rejecting = MockServer::start().await;
    let untouched = MockServer::start().await;
    any_chat()
        .respond_with(ResponseTemplate::new(422).set_body_string("bad field"))
        .mount(&rejecting)
        .await;
    any_chat()
        .respond_with(text_completion("never"))
        .expect(0)
        .mount(&untouched)
        .await;
    let models = vec![model_on("A", &rejecting), model_on("B", &untouched)];
    let err = client()
        .chat_stream(request_for(models, false), |_| {})
        .await
        .unwrap_err();
    assert!(err.starts_with("A: "), "{err}");
}

#[tokio::test]
async fn unreachable_endpoint_reports_label_without_key() {
    let mut spec = model_on("Qwen", &MockServer::start().await);
    spec.base_url = "http://127.0.0.1:9/v1".into();
    spec.api_key = "kb-secret".into();
    let started = Instant::now();
    let err = client()
        .chat_stream(request_for(vec![spec], true), |_| {})
        .await
        .unwrap_err();
    assert!(err.starts_with("All models failed — "), "{err}");
    assert!(err.contains("Qwen"));
    assert!(!err.contains("kb-secret"));
    assert!(started.elapsed() < UNREACHABLE_DEADLINE);
}

#[tokio::test]
async fn single_slot_endpoint_serializes_requests() {
    let server = MockServer::start().await;
    any_chat()
        .respond_with(text_completion("ok").set_delay(SLOW_REPLY))
        .mount(&server)
        .await;
    let llm = client();
    let models = vec![model_on("A", &server)];
    llm.slots().set_capacity(&models[0].base_url, 1);
    let started = Instant::now();
    let (left, right) = tokio::join!(
        llm.chat(request_for(models.clone(), false)),
        llm.chat(request_for(models, false))
    );
    assert!(left.is_ok() && right.is_ok());
    assert!(started.elapsed() >= SLOW_REPLY * 2);
}

#[tokio::test]
async fn endpoints_run_parallel_requests_by_default() {
    let server = MockServer::start().await;
    any_chat()
        .respond_with(text_completion("ok").set_delay(SLOW_REPLY))
        .mount(&server)
        .await;
    let llm = client();
    let models = vec![model_on("A", &server)];
    let started = Instant::now();
    let (left, right) = tokio::join!(
        llm.chat(request_for(models.clone(), false)),
        llm.chat(request_for(models, false))
    );
    assert!(left.is_ok() && right.is_ok());
    assert!(started.elapsed() < SLOW_REPLY * 2);
}

#[tokio::test]
async fn empty_model_list_reports_settings_hint() {
    let err = client()
        .chat(request_for(Vec::new(), false))
        .await
        .unwrap_err();
    assert_eq!(err, agentic_core::llm::NO_MODELS_ERROR);
}
