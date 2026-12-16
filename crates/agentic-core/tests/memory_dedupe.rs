use agentic_core::memory::{
    EMBED_SECRET_KEY, EMBEDDINGS_NOT_CONFIGURED, EmbeddingConfig, MemoryStore, MemoryTarget,
    cosine, semantic_duplicate,
};
use agentic_core::settings::{AgentSettings, Secrets};
use serde_json::{Value, json};
use tempfile::TempDir;
use wiremock::matchers::{header, method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

const KEY: &str = "sk-embed-test";

fn config(server: &MockServer, key: Option<&str>) -> EmbeddingConfig {
    EmbeddingConfig {
        base_url: format!("{}/v1", server.uri()),
        model: "embed-small".into(),
        api_key: key.map(str::to_string),
    }
}

fn vectors(rows: &[[f32; 2]]) -> Value {
    let data: Vec<Value> = rows.iter().map(|row| json!({"embedding": row})).collect();
    json!({"data": data})
}

async fn provider(rows: &[[f32; 2]]) -> MockServer {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/v1/embeddings"))
        .respond_with(ResponseTemplate::new(200).set_body_json(vectors(rows)))
        .mount(&server)
        .await;
    server
}

#[tokio::test]
async fn without_configuration_the_error_says_what_to_set() {
    let http = reqwest::Client::new();
    let entries = vec!["kopi".to_string()];
    let error = semantic_duplicate(&http, None, &entries, "teh")
        .await
        .unwrap_err();
    assert_eq!(error, EMBEDDINGS_NOT_CONFIGURED);
    assert!(error.contains("embed_base") && error.contains("secrets.json"));
}

#[tokio::test]
async fn without_key_a_rejected_request_explains_the_missing_key() {
    let server = MockServer::start().await;
    let body = json!({"error": {"message": "missing api key"}});
    Mock::given(path("/v1/embeddings"))
        .respond_with(ResponseTemplate::new(401).set_body_json(body))
        .mount(&server)
        .await;
    let http = reqwest::Client::new();
    let entries = vec!["kopi".to_string()];
    let error = semantic_duplicate(&http, Some(&config(&server, None)), &entries, "teh")
        .await
        .unwrap_err();
    assert_eq!(
        error,
        "Embeddings request failed (HTTP 401: missing api key); no embeddings API key is stored under \"embed\" in secrets.json."
    );
}

#[tokio::test]
async fn sends_bearer_key_and_flags_near_duplicates() {
    let server = MockServer::start().await;
    Mock::given(path("/v1/embeddings"))
        .and(header("authorization", format!("Bearer {KEY}").as_str()))
        .respond_with(ResponseTemplate::new(200).set_body_json(vectors(&[
            [1.0, 0.0],
            [0.0, 1.0],
            [0.99, 0.05],
        ])))
        .mount(&server)
        .await;
    let http = reqwest::Client::new();
    let entries = vec!["Suka kopi".to_string(), "Dark mode".to_string()];
    let found = semantic_duplicate(
        &http,
        Some(&config(&server, Some(KEY))),
        &entries,
        "Gemar kopi",
    )
    .await
    .unwrap();
    assert_eq!(found.as_deref(), Some("Suka kopi"));
}

#[tokio::test]
async fn add_deduped_skips_similar_and_saves_new_entries() {
    let dir = TempDir::new().unwrap();
    let store = MemoryStore::at(dir.path().to_path_buf());
    store.add(MemoryTarget::Memory, "Suka kopi").unwrap();
    let http = reqwest::Client::new();
    let similar = provider(&[[1.0, 0.0], [0.98, 0.1]]).await;
    let out = store
        .add_deduped(
            &http,
            &config(&similar, None),
            MemoryTarget::Memory,
            "Gemar kopi",
        )
        .await
        .unwrap();
    assert_eq!(out, "Sudah tersimpan di MEMORY.md (mirip): Suka kopi");
    let different = provider(&[[1.0, 0.0], [0.0, 1.0]]).await;
    store
        .add_deduped(
            &http,
            &config(&different, None),
            MemoryTarget::Memory,
            "Dark mode",
        )
        .await
        .unwrap();
    assert_eq!(store.list(MemoryTarget::Memory), ["Suka kopi", "Dark mode"]);
}

#[tokio::test]
async fn provider_failure_still_saves_with_a_clear_notice() {
    let dir = TempDir::new().unwrap();
    let store = MemoryStore::at(dir.path().to_path_buf());
    store.add(MemoryTarget::Memory, "Suka kopi").unwrap();
    let server = MockServer::start().await;
    Mock::given(path("/v1/embeddings"))
        .respond_with(ResponseTemplate::new(500))
        .mount(&server)
        .await;
    let http = reqwest::Client::new();
    let out = store
        .add_deduped(
            &http,
            &config(&server, Some(KEY)),
            MemoryTarget::Memory,
            "Teh hijau",
        )
        .await
        .unwrap();
    assert_eq!(
        out,
        "Disimpan ke MEMORY.md: Teh hijau (semantic dedupe unavailable: Embeddings request failed (HTTP 500: no details); check the embeddings API key.)"
    );
}

#[test]
fn config_needs_base_and_model_and_redacts_key() {
    let mut settings = AgentSettings::default();
    let secrets = Secrets::from([(EMBED_SECRET_KEY.to_string(), KEY.to_string())]);
    assert!(EmbeddingConfig::from_settings(&settings, &secrets).is_none());
    settings.embed_base = "http://embed.local/v1".into();
    settings.embed_model = "embed-small".into();
    let config = EmbeddingConfig::from_settings(&settings, &secrets).unwrap();
    assert_eq!(config.api_key.as_deref(), Some(KEY));
    let debug = format!("{config:?}");
    assert!(!debug.contains(KEY) && debug.contains("[REDACTED]"));
}

#[test]
fn cosine_prefers_parallel_vectors() {
    assert!(cosine(&[1.0, 0.0], &[2.0, 0.0]) > cosine(&[1.0, 0.0], &[0.0, 1.0]));
    assert_eq!(cosine(&[0.0, 0.0], &[1.0, 0.0]), 0.0);
}
