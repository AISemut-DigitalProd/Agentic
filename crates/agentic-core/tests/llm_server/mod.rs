#![allow(dead_code)]

use agentic_core::llm::{ChatRequest, ModelSpec, SwitchMode};
use serde_json::json;
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockBuilder, MockServer, ResponseTemplate};

pub const CHAT_PATH: &str = "/v1/chat/completions";

pub const NAVIGATE_SSE: &str = concat!(
    "data: {\"choices\":[{\"delta\":{\"tool_calls\":[{\"index\":0,\"id\":\"c1\",\"function\":{\"name\":\"navigate\",\"arguments\":\"{\\\"url\\\":\"}}]}}]}\n\n",
    "data: {\"choices\":[{\"delta\":{\"tool_calls\":[{\"index\":0,\"function\":{\"arguments\":\"\\\"https://example.com\\\"}\"}}]}}]}\n\n",
    "data: [DONE]\n\n"
);

pub fn any_chat() -> MockBuilder {
    Mock::given(method("POST")).and(path(CHAT_PATH))
}

pub fn sse_response(body: &str) -> ResponseTemplate {
    ResponseTemplate::new(200)
        .insert_header("content-type", "text/event-stream")
        .set_body_string(body)
}

pub fn text_completion(text: &str) -> ResponseTemplate {
    ResponseTemplate::new(200).set_body_json(json!({
        "choices": [{"message": {"role": "assistant", "content": text}}],
        "usage": {"prompt_tokens": 3, "completion_tokens": 1}
    }))
}

pub fn model_on(label: &str, server: &MockServer) -> ModelSpec {
    ModelSpec {
        label: label.into(),
        base_url: format!("{}/v1", server.uri()),
        model: format!("model-{label}"),
        ..Default::default()
    }
}

pub fn request_for(models: Vec<ModelSpec>, with_tools: bool) -> ChatRequest {
    let tools = if with_tools {
        vec![
            json!({"type":"function","function":{"name":"navigate","parameters":{"type":"object"}}}),
        ]
    } else {
        Vec::new()
    };
    ChatRequest {
        models,
        priority_count: 0,
        mode: SwitchMode::Priority,
        messages: vec![json!({"role":"user","content":"Open https://example.com"})],
        tools,
        auxiliary_label: String::new(),
        global_effort: None,
    }
}
