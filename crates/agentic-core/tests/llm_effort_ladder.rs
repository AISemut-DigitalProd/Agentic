mod llm_server;

use agentic_core::llm::{ChatRequest, LlmClient};
use llm_server::{NAVIGATE_SSE, any_chat, model_on, request_for, sse_response, text_completion};
use serde_json::json;
use wiremock::MockServer;
use wiremock::matchers::body_partial_json;

const RUNAWAY_CHARS: usize = 21_000;
const ANSWER_SSE: &str = concat!(
    "data: {\"choices\":[{\"delta\":{\"content\":\"done\"}}]}\n\n",
    "data: [DONE]\n\n"
);

fn runaway_reasoning_sse() -> String {
    let event = json!({"choices":[{"delta":{"reasoning_content": "x".repeat(RUNAWAY_CHARS)}}]});
    format!("data: {event}\n\ndata: [DONE]\n\n")
}

fn max_effort_request(server: &MockServer) -> ChatRequest {
    ChatRequest {
        global_effort: Some("max"),
        ..request_for(vec![model_on("A", server)], false)
    }
}

#[tokio::test]
async fn runaway_reasoning_retries_with_lower_effort() {
    let server = MockServer::start().await;
    any_chat()
        .and(body_partial_json(json!({"reasoning_effort": "max"})))
        .respond_with(sse_response(&runaway_reasoning_sse()))
        .expect(1)
        .mount(&server)
        .await;
    any_chat()
        .and(body_partial_json(json!({"reasoning_effort": "high"})))
        .respond_with(sse_response(ANSWER_SSE))
        .expect(1)
        .mount(&server)
        .await;
    let client = LlmClient::new(reqwest::Client::new());
    let reply = client
        .chat_stream(max_effort_request(&server), |_| {})
        .await
        .unwrap();
    assert_eq!(reply.content, "done");
}

#[tokio::test]
async fn exhausted_ladder_reports_every_effort() {
    let server = MockServer::start().await;
    any_chat()
        .respond_with(sse_response(&runaway_reasoning_sse()))
        .mount(&server)
        .await;
    let client = LlmClient::new(reqwest::Client::new());
    let error = client
        .chat_stream(max_effort_request(&server), |_| {})
        .await
        .unwrap_err();
    assert!(error.starts_with("All models failed — A: effort=max: reasoning budget exceeded"));
    assert!(error.contains("effort=high: reasoning only"));
    assert!(error.contains("effort=default: reasoning only"));
}

#[tokio::test]
async fn exhausted_ladder_falls_back_to_plain_completion() {
    let server = MockServer::start().await;
    any_chat()
        .and(body_partial_json(json!({"stream": true})))
        .respond_with(sse_response(&runaway_reasoning_sse()))
        .mount(&server)
        .await;
    any_chat()
        .and(body_partial_json(json!({"stream": false})))
        .respond_with(text_completion("plain"))
        .mount(&server)
        .await;
    let client = LlmClient::new(reqwest::Client::new());
    let reply = client
        .chat_stream(max_effort_request(&server), |_| {})
        .await
        .unwrap();
    assert_eq!(reply.content, "plain");
}

#[tokio::test]
async fn answered_stream_is_not_retried() {
    let server = MockServer::start().await;
    any_chat()
        .respond_with(sse_response(NAVIGATE_SSE))
        .expect(1)
        .mount(&server)
        .await;
    let request = ChatRequest {
        global_effort: Some("max"),
        ..request_for(vec![model_on("A", &server)], true)
    };
    let client = LlmClient::new(reqwest::Client::new());
    let reply = client.chat_stream(request, |_| {}).await.unwrap();
    assert_eq!(reply.tool_calls[0].name, "navigate");
}
