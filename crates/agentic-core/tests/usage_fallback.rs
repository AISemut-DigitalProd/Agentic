mod llm_server;

use agentic_core::llm::{ChatReply, LlmClient};
use agentic_core::usage::estimate_tokens;
use llm_server::{any_chat, model_on, request_for, sse_response};
use serde_json::{Value, json};
use wiremock::{MockServer, ResponseTemplate};

const ALTERNATE_KEYS_SSE: &str = concat!(
    "data: {\"choices\":[{\"delta\":{\"content\":\"hello world\"}}]}\n\n",
    "data: {\"choices\":[],\"usage\":{\"input_tokens\":40,\"output_tokens\":9,\"cache_read_input_tokens\":30}}\n\n",
    "data: [DONE]\n\n"
);
const GROWING_USAGE_SSE: &str = concat!(
    "data: {\"choices\":[{\"delta\":{\"content\":\"hi\"}}],\"usage\":{\"prompt_tokens\":50,\"completion_tokens\":2}}\n\n",
    "data: {\"choices\":[],\"usage\":{\"prompt_tokens\":50,\"completion_tokens\":8,\"prompt_tokens_details\":{\"cached_tokens\":10}}}\n\n",
    "data: {\"choices\":[],\"usage\":{\"prompt_tokens\":0,\"completion_tokens\":0}}\n\n",
    "data: [DONE]\n\n"
);
const CACHED_MAX_SSE: &str = concat!(
    "data: {\"choices\":[{\"delta\":{\"content\":\"x\"}}]}\n\n",
    "data: {\"choices\":[],\"usage\":{\"prompt_tokens\":10,\"completion_tokens\":1,\"prompt_tokens_details\":{\"cached_tokens\":4},\"cache_read_input_tokens\":6}}\n\n",
    "data: [DONE]\n\n"
);
const NO_USAGE_SSE: &str = concat!(
    "data: {\"choices\":[{\"delta\":{\"content\":\"twelve chars\"}}]}\n\n",
    "data: [DONE]\n\n"
);
const SHORT_REPLY: &str = "ok";
const TWELVE_CHARS_TOKENS: u64 = 3;

fn completion(message: Value, usage: Value) -> ResponseTemplate {
    ResponseTemplate::new(200).set_body_json(json!({
        "choices": [{"message": message}],
        "usage": usage
    }))
}

async fn stream_reply(body: &str) -> ChatReply {
    let server = MockServer::start().await;
    any_chat()
        .respond_with(sse_response(body))
        .mount(&server)
        .await;
    let client = LlmClient::new(reqwest::Client::new());
    let request = request_for(vec![model_on("Qwen", &server)], false);
    client.chat_stream(request, |_| {}).await.unwrap()
}

async fn plain_reply(response: ResponseTemplate) -> (ChatReply, u64) {
    let server = MockServer::start().await;
    any_chat().respond_with(response).mount(&server).await;
    let client = LlmClient::new(reqwest::Client::new());
    let request = request_for(vec![model_on("Aux", &server)], false);
    let request_text = serde_json::to_string(&request.messages).unwrap();
    let reply = client.chat(request).await.unwrap();
    (reply, estimate_tokens(&request_text))
}

fn counts(reply: &ChatReply) -> (u64, u64, u64) {
    (reply.input_tokens, reply.output_tokens, reply.cached_tokens)
}

#[test]
fn estimate_has_a_floor_of_one_and_counts_characters() {
    assert_eq!(estimate_tokens(""), 1);
    assert_eq!(estimate_tokens("abc"), 1);
    assert_eq!(estimate_tokens("abcde"), 2);
    assert_eq!(estimate_tokens("ééééééé"), 2);
}

#[tokio::test]
async fn streaming_reads_alternate_usage_keys() {
    let reply = stream_reply(ALTERNATE_KEYS_SSE).await;
    assert_eq!(counts(&reply), (40, 9, 30));
}

#[tokio::test]
async fn streaming_keeps_the_largest_count_across_events() {
    let reply = stream_reply(GROWING_USAGE_SSE).await;
    assert_eq!(counts(&reply), (50, 8, 10));
}

#[tokio::test]
async fn streaming_cached_is_the_larger_of_both_sources() {
    let reply = stream_reply(CACHED_MAX_SSE).await;
    assert_eq!(reply.cached_tokens, 6);
}

#[tokio::test]
async fn streaming_without_usage_fills_the_reply_estimates() {
    let reply = stream_reply(NO_USAGE_SSE).await;
    assert!(reply.input_tokens >= 1);
    assert_eq!(reply.output_tokens, TWELVE_CHARS_TOKENS);
}

#[tokio::test]
async fn non_streaming_reads_alternate_usage_keys() {
    let response = completion(
        json!({"role": "assistant", "content": SHORT_REPLY}),
        json!({"input_tokens": 12, "output_tokens": 5, "cache_read_input_tokens": 8}),
    );
    let (reply, _) = plain_reply(response).await;
    assert_eq!(counts(&reply), (12, 5, 8));
}

#[tokio::test]
async fn zero_input_falls_back_to_the_request_estimate() {
    let response = completion(
        json!({"role": "assistant", "content": SHORT_REPLY}),
        json!({"prompt_tokens": 0, "completion_tokens": 4}),
    );
    let (reply, request_estimate) = plain_reply(response).await;
    assert_eq!(reply.input_tokens, request_estimate);
    assert_eq!(reply.output_tokens, 4);
}

#[tokio::test]
async fn zero_output_with_text_falls_back_to_the_text_estimate() {
    let response = completion(
        json!({"role": "assistant", "content": "twelve chars"}),
        json!({"prompt_tokens": 7, "completion_tokens": 0}),
    );
    let (reply, _) = plain_reply(response).await;
    assert_eq!(
        (reply.input_tokens, reply.output_tokens),
        (7, TWELVE_CHARS_TOKENS)
    );
}

#[tokio::test]
async fn zero_output_without_text_stays_zero() {
    let response = completion(
        json!({"role": "assistant", "content": "", "tool_calls": [{
            "id": "call_1",
            "type": "function",
            "function": {"name": "navigate", "arguments": "{}"}
        }]}),
        json!({"prompt_tokens": 7, "completion_tokens": 0}),
    );
    let (reply, _) = plain_reply(response).await;
    assert_eq!((reply.input_tokens, reply.output_tokens), (7, 0));
}
