#[allow(dead_code)]
mod llm_server;

use std::time::Duration;

use agentic_core::llm::{
    CONNECTION_TIMEOUT_ERROR, MODEL_NOT_CONFIGURED_ERROR, ModelSpec, test_connection,
};
use llm_server::{any_chat, model_on, text_completion};
use serde_json::json;
use wiremock::{MockServer, ResponseTemplate};

const TEST_TIMEOUT: Duration = Duration::from_secs(5);
const SHORT_TIMEOUT: Duration = Duration::from_millis(100);
const SLOW_REPLY: Duration = Duration::from_millis(500);

#[tokio::test]
async fn reachable_model_reports_its_name() {
    let server = MockServer::start().await;
    any_chat()
        .respond_with(text_completion("ok"))
        .mount(&server)
        .await;
    let reply = test_connection(model_on("A", &server), TEST_TIMEOUT).await;
    assert_eq!(reply, Ok("A".to_string()));
}

#[tokio::test]
async fn unconfigured_model_is_rejected_without_request() {
    let reply = test_connection(ModelSpec::default(), TEST_TIMEOUT).await;
    assert_eq!(reply, Err(MODEL_NOT_CONFIGURED_ERROR.to_string()));
}

#[tokio::test]
async fn rejected_key_reports_an_error() {
    let server = MockServer::start().await;
    any_chat()
        .respond_with(
            ResponseTemplate::new(401)
                .set_body_json(json!({"error":{"message":"Invalid API Key"}})),
        )
        .mount(&server)
        .await;
    let reply = test_connection(model_on("A", &server), TEST_TIMEOUT).await;
    assert!(reply.is_err());
}

#[tokio::test]
async fn slow_model_times_out() {
    let server = MockServer::start().await;
    any_chat()
        .respond_with(text_completion("ok").set_delay(SLOW_REPLY))
        .mount(&server)
        .await;
    let reply = test_connection(model_on("A", &server), SHORT_TIMEOUT).await;
    assert_eq!(reply, Err(CONNECTION_TIMEOUT_ERROR.to_string()));
}
