mod llm_server;

use std::time::Duration;

use agentic_core::llm::{PROBE_TOOL_NAME, test_tool_calling};
use llm_server::{any_chat, model_on, text_completion};
use serde_json::json;
use wiremock::{MockServer, ResponseTemplate};

const TEST_TIMEOUT: Duration = Duration::from_secs(5);

fn tool_call_completion() -> ResponseTemplate {
    ResponseTemplate::new(200).set_body_json(json!({
        "choices": [{"message": {
            "role": "assistant",
            "content": null,
            "tool_calls": [{
                "id": "c1",
                "type": "function",
                "function": {"name": PROBE_TOOL_NAME, "arguments": "{\"status\":\"ok\"}"}
            }]
        }}],
        "usage": {"prompt_tokens": 3, "completion_tokens": 1}
    }))
}

#[tokio::test]
async fn model_that_calls_the_probe_tool_supports_tools() {
    let server = MockServer::start().await;
    any_chat()
        .respond_with(tool_call_completion())
        .mount(&server)
        .await;
    let works = test_tool_calling(model_on("A", &server), TEST_TIMEOUT).await;
    assert_eq!(works, Ok(true));
}

#[tokio::test]
async fn model_that_answers_in_text_does_not_support_tools() {
    let server = MockServer::start().await;
    any_chat()
        .respond_with(text_completion("ok"))
        .mount(&server)
        .await;
    let works = test_tool_calling(model_on("A", &server), TEST_TIMEOUT).await;
    assert_eq!(works, Ok(false));
}
