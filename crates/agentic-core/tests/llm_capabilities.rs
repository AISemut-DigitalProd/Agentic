use agentic_core::llm::{EndpointCapabilities, ModelSpec, apply_capabilities, probe_capabilities};
use serde_json::json;
use wiremock::matchers::{header, method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

const QWEN_MODEL_ID: &str = "/mnt/hdd/nmd/models/qwen4/Qwen4-35B-A3B-Q4_K_M-00001-of-00003.gguf";

async fn mount_models(server: &MockServer) {
    Mock::given(method("GET"))
        .and(path("/v1/models"))
        .and(header("authorization", "Bearer kb-key"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{
                "id": QWEN_MODEL_ID,
                "meta": {"n_ctx": 262144},
                "architecture": {"input_modalities": ["text"]}
            }]
        })))
        .mount(server)
        .await;
}

#[tokio::test]
async fn reads_models_and_props_like_kroombox() {
    let server = MockServer::start().await;
    mount_models(&server).await;
    Mock::given(method("GET"))
        .and(path("/props"))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_json(json!({"total_slots":1,"modalities":{"vision":false}})),
        )
        .mount(&server)
        .await;
    let base_url = format!("{}/v1", server.uri());
    let caps = probe_capabilities(&reqwest::Client::new(), &base_url, "kb-key")
        .await
        .unwrap();
    assert_eq!(caps.model_ids, [QWEN_MODEL_ID]);
    assert_eq!(caps.context_tokens, Some(262_144));
    assert!(!caps.vision);
    assert_eq!(caps.total_slots, Some(1));
}

#[tokio::test]
async fn missing_props_still_succeeds() {
    let server = MockServer::start().await;
    mount_models(&server).await;
    let base_url = format!("{}/v1/", server.uri());
    let caps = probe_capabilities(&reqwest::Client::new(), &base_url, "kb-key")
        .await
        .unwrap();
    assert_eq!(caps.total_slots, None);
    assert_eq!(caps.context_tokens, Some(262_144));
}

#[tokio::test]
async fn unauthorized_models_call_fails_without_key_in_message() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/v1/models"))
        .respond_with(
            ResponseTemplate::new(401)
                .set_body_json(json!({"error":{"message":"Invalid API Key"}})),
        )
        .mount(&server)
        .await;
    let base_url = format!("{}/v1", server.uri());
    let err = probe_capabilities(&reqwest::Client::new(), &base_url, "kb-secret")
        .await
        .unwrap_err();
    assert!(err.contains("Invalid API Key"));
    assert!(!err.contains("kb-secret"));
}

#[test]
fn apply_fills_only_default_fields() {
    let caps = EndpointCapabilities {
        model_ids: vec!["m".into()],
        context_tokens: Some(262_144),
        vision: true,
        total_slots: Some(1),
    };
    let mut blank = ModelSpec::default();
    apply_capabilities(&mut blank, &caps);
    assert_eq!((blank.context_tokens, blank.vision), (262_144, true));
    let mut configured = ModelSpec {
        context_tokens: 4_096,
        ..Default::default()
    };
    apply_capabilities(&mut configured, &caps);
    assert_eq!(configured.context_tokens, 4_096);
}
