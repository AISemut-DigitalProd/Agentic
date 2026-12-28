mod llm_server;

use std::sync::Arc;
use std::time::Duration;

use agentic_core::agent::{LlmBridge, LlmPort, ReplySlot, take_slot};
use agentic_core::llm::LlmClient;
use llm_server::{NAVIGATE_SSE, any_chat, model_on, request_for, sse_response, text_completion};
use serde_json::json;
use wiremock::MockServer;

const POLL_INTERVAL: Duration = Duration::from_millis(20);
const POLL_ATTEMPTS: usize = 250;
const SLOW_REPLY: Duration = Duration::from_millis(300);

async fn wait_for_reply(slot: &ReplySlot) -> Result<agentic_core::llm::ChatReply, String> {
    for _ in 0..POLL_ATTEMPTS {
        if let Some(reply) = take_slot(slot) {
            return reply;
        }
        tokio::time::sleep(POLL_INTERVAL).await;
    }
    panic!("bridge never filled the reply slot");
}

fn bridge_for(server: &MockServer, with_tools: bool) -> LlmBridge {
    let client = Arc::new(LlmClient::new(reqwest::Client::new()));
    let template = request_for(vec![model_on("A", server)], with_tools);
    LlmBridge::new(client, tokio::runtime::Handle::current(), template)
}

#[tokio::test(flavor = "multi_thread")]
async fn bridge_streams_tool_call_into_slot() {
    let server = MockServer::start().await;
    any_chat()
        .respond_with(sse_response(NAVIGATE_SSE))
        .mount(&server)
        .await;
    let bridge = bridge_for(&server, true);
    let slot = ReplySlot::default();
    bridge.start(vec![json!({"role":"user","content":"go"})], slot.clone());
    let reply = wait_for_reply(&slot).await.unwrap();
    assert_eq!(reply.tool_calls[0].name, "navigate");
    assert_eq!(
        bridge.stream_sink().lock().unwrap().reasoning,
        "Preparing tool navigate…\n"
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn bridge_reports_non_stream_fallback_text() {
    let server = MockServer::start().await;
    any_chat()
        .respond_with(text_completion("hello"))
        .mount(&server)
        .await;
    let bridge = bridge_for(&server, false);
    let slot = ReplySlot::default();
    bridge.start(vec![json!({"role":"user","content":"hi"})], slot.clone());
    let reply = wait_for_reply(&slot).await.unwrap();
    assert_eq!(reply.content, "hello");
    assert_eq!(bridge.stream_sink().lock().unwrap().content, "hello");
}

#[tokio::test(flavor = "multi_thread")]
async fn cancelled_request_never_fills_the_slot() {
    let server = MockServer::start().await;
    any_chat()
        .respond_with(sse_response(NAVIGATE_SSE).set_delay(SLOW_REPLY))
        .mount(&server)
        .await;
    let bridge = bridge_for(&server, true);
    let slot = ReplySlot::default();
    bridge.start(vec![json!({"role":"user","content":"go"})], slot.clone());
    bridge.cancel_in_flight();
    tokio::time::sleep(SLOW_REPLY * 2).await;
    assert!(take_slot(&slot).is_none());
    assert!(bridge.stream_sink().lock().unwrap().reasoning.is_empty());
}
