use agentic_core::llm::{
    ChatRequest, LlmClient, ModelSpec, SwitchMode, apply_capabilities, probe_capabilities,
};
use serde_json::json;

const BASE_URL_VAR: &str = "AGENTIC_BASE_URL";
const API_KEY_VAR: &str = "AGENTIC_API_KEY";

fn navigate_tool() -> serde_json::Value {
    json!({
        "type": "function",
        "function": {
            "name": "navigate",
            "description": "Open a URL in the current tab.",
            "parameters": {
                "type": "object",
                "properties": {"url": {"type": "string"}},
                "required": ["url"]
            }
        }
    })
}

#[tokio::test]
#[ignore = "needs AGENTIC_BASE_URL and AGENTIC_API_KEY for the live Qwen endpoint"]
async fn qwen_calls_navigate_tool() {
    let base_url = std::env::var(BASE_URL_VAR).expect("AGENTIC_BASE_URL");
    let api_key = std::env::var(API_KEY_VAR).expect("AGENTIC_API_KEY");
    let http = reqwest::Client::new();
    let caps = probe_capabilities(&http, &base_url, &api_key)
        .await
        .unwrap();
    let mut spec = ModelSpec {
        label: "Qwen".into(),
        base_url,
        model: caps.model_ids.first().cloned().expect("a model id"),
        api_key,
        ..Default::default()
    };
    apply_capabilities(&mut spec, &caps);
    let request = ChatRequest {
        models: vec![spec],
        mode: SwitchMode::Priority,
        messages: vec![json!({"role":"user","content":"Open https://example.com"})],
        tools: vec![navigate_tool()],
        ..Default::default()
    };
    let reply = LlmClient::new(http)
        .chat_stream(request, |_| {})
        .await
        .unwrap();
    let call = reply
        .tool_calls
        .iter()
        .find(|call| call.name == "navigate")
        .expect("navigate tool call");
    assert!(
        call.arguments["url"]
            .as_str()
            .unwrap()
            .contains("example.com")
    );
}
