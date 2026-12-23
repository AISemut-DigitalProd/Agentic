mod llm_server;

use std::time::Instant;

use agentic_core::llm::{
    KeyPoolConfig, KeyPoolSet, LlmClient, ModelSpec, PRIMARY_KEY_REFERENCE, QUOTA_COOLDOWN,
    RATE_LIMIT_COOLDOWN,
};
use agentic_core::settings::{
    AgentSettings, Secrets, add_extra_keys, extra_key_references, remove_extra_key,
    replace_extra_keys,
};
use llm_server::{CHAT_PATH, model_on, request_for, text_completion};
use serde_json::json;
use wiremock::matchers::{header, method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

const FIRST_KEY: &str = "sk-first-key-000000";
const SECOND_KEY: &str = "sk-second-key-11111";
const EXTRA_REFERENCE: &str = "poolkey:A:1";
const LABEL: &str = "A";

fn keyed_model(server: &MockServer) -> ModelSpec {
    ModelSpec {
        api_key: FIRST_KEY.into(),
        ..model_on(LABEL, server)
    }
}

fn client_for(model: &ModelSpec) -> LlmClient {
    let config = KeyPoolConfig([(LABEL.to_string(), vec![EXTRA_REFERENCE.to_string()])].into());
    let secrets = Secrets::from([(EXTRA_REFERENCE.to_string(), SECOND_KEY.to_string())]);
    let pools = KeyPoolSet::for_models(&config, &secrets, std::slice::from_ref(model));
    LlmClient::new(reqwest::Client::new()).with_key_pools(pools)
}

async fn reject_first_key_with(server: &MockServer, message: &str) {
    Mock::given(method("POST"))
        .and(path(CHAT_PATH))
        .and(header(
            "authorization",
            format!("Bearer {FIRST_KEY}").as_str(),
        ))
        .respond_with(
            ResponseTemplate::new(429).set_body_json(json!({"error": {"message": message}})),
        )
        .expect(1..=2)
        .mount(server)
        .await;
    Mock::given(method("POST"))
        .and(path(CHAT_PATH))
        .and(header(
            "authorization",
            format!("Bearer {SECOND_KEY}").as_str(),
        ))
        .respond_with(text_completion("served by second key"))
        .mount(server)
        .await;
}

fn first_key_view(client: &LlmClient) -> agentic_core::llm::KeyView {
    client.key_pools().view(Instant::now())[LABEL][0].clone()
}

#[tokio::test]
async fn rate_limited_key_cools_down_for_sixty_seconds_and_next_key_serves() {
    let server = MockServer::start().await;
    reject_first_key_with(&server, "Rate limit reached, too many requests").await;
    let model = keyed_model(&server);
    let client = client_for(&model);
    let reply = client.chat(request_for(vec![model], false)).await.unwrap();
    assert_eq!(reply.content, "served by second key");
    let first = first_key_view(&client);
    assert_eq!(first.reference, PRIMARY_KEY_REFERENCE);
    assert_eq!(first.state, "cooling_down");
    let wait = first.retry_in_secs.unwrap();
    assert!(wait > 0 && wait <= RATE_LIMIT_COOLDOWN.as_secs());
}

#[tokio::test]
async fn quota_exhausted_key_is_parked_for_an_hour() {
    let server = MockServer::start().await;
    reject_first_key_with(
        &server,
        "You exceeded your current quota (insufficient_quota)",
    )
    .await;
    let model = keyed_model(&server);
    let client = client_for(&model);
    client.chat(request_for(vec![model], false)).await.unwrap();
    let first = first_key_view(&client);
    assert_eq!(first.state, "exhausted");
    assert!(first.retry_in_secs.unwrap() > RATE_LIMIT_COOLDOWN.as_secs());
    assert!(first.retry_in_secs.unwrap() <= QUOTA_COOLDOWN.as_secs());
}

#[tokio::test]
async fn rotation_also_applies_to_streaming_requests() {
    let server = MockServer::start().await;
    reject_first_key_with(&server, "rate limit exceeded").await;
    let model = keyed_model(&server);
    let client = client_for(&model);
    let reply = client
        .chat_stream(request_for(vec![model], false), |_| {})
        .await
        .unwrap();
    assert_eq!(reply.content, "served by second key");
}

#[tokio::test]
async fn model_without_extra_keys_uses_its_single_key_unchanged() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path(CHAT_PATH))
        .and(header(
            "authorization",
            format!("Bearer {FIRST_KEY}").as_str(),
        ))
        .respond_with(text_completion("plain"))
        .mount(&server)
        .await;
    let model = keyed_model(&server);
    let client = LlmClient::new(reqwest::Client::new());
    let reply = client.chat(request_for(vec![model], false)).await.unwrap();
    assert_eq!(reply.content, "plain");
    assert!(client.key_pools().view(Instant::now()).is_empty());
}

#[test]
fn extra_keys_are_stored_by_reference_and_never_in_settings() {
    let mut settings = AgentSettings::default();
    let mut secrets = Secrets::default();
    add_extra_keys(
        &mut settings,
        &mut secrets,
        LABEL,
        &[" k1 ".into(), "k2".into(), "k1".into(), String::new()],
    );
    let references = extra_key_references(&settings, LABEL);
    assert_eq!(references.len(), 2);
    assert_eq!(secrets.get(&references[0]), Some("k1"));
    assert_eq!(secrets.get(&references[1]), Some("k2"));
    let serialized = serde_json::to_string(&settings).unwrap();
    assert!(!serialized.contains("k1") && !serialized.contains("k2"));
}

#[test]
fn replacing_and_removing_extra_keys_cleans_the_vault() {
    let mut settings = AgentSettings::default();
    let mut secrets = Secrets::default();
    add_extra_keys(&mut settings, &mut secrets, LABEL, &["old".into()]);
    replace_extra_keys(&mut settings, &mut secrets, LABEL, &["new".into()]);
    let new_reference = extra_key_references(&settings, LABEL).remove(0);
    assert_eq!(secrets.get(&new_reference), Some("new"));
    assert!(!remove_extra_key(
        &mut settings,
        &mut secrets,
        LABEL,
        "missing"
    ));
    assert!(remove_extra_key(
        &mut settings,
        &mut secrets,
        LABEL,
        &new_reference
    ));
    assert_eq!(secrets.get(&new_reference), None);
    assert!(settings.agent_key_pool.0.is_empty());
}
