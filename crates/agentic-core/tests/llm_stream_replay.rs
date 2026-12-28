mod llm_server;

use agentic_core::llm::LlmClient;
use llm_server::{model_on, request_for, text_completion};
use serde_json::json;
use wiremock::matchers::body_partial_json;
use wiremock::{Mock, MockServer, ResponseTemplate};

#[tokio::test]
async fn rate_limited_stream_is_not_replayed_on_the_same_model() {
    let server = MockServer::start().await;
    Mock::given(body_partial_json(json!({"stream":true})))
        .respond_with(
            ResponseTemplate::new(429)
                .insert_header("retry-after", "30")
                .set_body_string("rate limit"),
        )
        .mount(&server)
        .await;
    Mock::given(body_partial_json(json!({"stream":false})))
        .respond_with(text_completion("replayed"))
        .expect(0)
        .mount(&server)
        .await;
    let request = request_for(vec![model_on("A", &server)], false);
    let result = LlmClient::new(reqwest::Client::new())
        .chat_stream(request, |_| {})
        .await;
    assert!(result.is_err());
}
