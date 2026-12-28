use std::sync::Arc;
use std::time::Duration;

use agentic_core::llm::{ModelSpec, SavingPolicy};
use agentic_core::models_registry::{
    CACHE_TTL_SECONDS, ModelsRegistry, RETRY_DELAY_SECONDS, apply_registry_prices, catalog_entries,
    fill_context_hints, load_seed, open_models_registry,
};
use serde_json::{Value, json};
use wiremock::matchers::{header, method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

#[path = "support/fake_clock.rs"]
mod fake_clock;
use fake_clock::FakeClock;

const START: u64 = 5_000_000;
const REGISTRY_PATH: &str = "/api.json";
const ETAG_VALUE: &str = "\"v1\"";
const BACKGROUND_WAIT: Duration = Duration::from_millis(300);

fn sample_registry() -> Value {
    json!({
        "acme": {"models": {
            "big-model": {
                "name": "Big Model",
                "limit": {"context": 64000},
                "cost": {"input": 2.5, "output": 10.0}
            },
            "tiny-model": {
                "name": "Tiny",
                "limit": {"context": 8000},
                "cost": {"input": 0.1, "output": 0.4}
            }
        }}
    })
}

fn registry_at(server: &MockServer, dir: &std::path::Path, clock: &FakeClock) -> ModelsRegistry {
    open_models_registry(
        reqwest::Client::new(),
        &format!("{}{REGISTRY_PATH}", server.uri()),
        dir.join("cache").join("models.json"),
        Arc::new(clock.clone()),
    )
}

async fn serve_registry(server: &MockServer) {
    Mock::given(method("GET"))
        .and(path(REGISTRY_PATH))
        .respond_with(
            ResponseTemplate::new(200)
                .insert_header("etag", ETAG_VALUE)
                .set_body_json(sample_registry()),
        )
        .mount(server)
        .await;
}

#[tokio::test]
async fn first_fetch_downloads_and_persists_to_disk() {
    let server = MockServer::start().await;
    serve_registry(&server).await;
    let dir = tempfile::tempdir().unwrap();
    let clock = FakeClock::at(START, 0);
    let registry = registry_at(&server, dir.path(), &clock);
    assert_eq!(
        registry.context_window("acme", "big-model").await,
        Some(64_000)
    );
    let seed = load_seed(&dir.path().join("cache").join("models.json")).unwrap();
    assert_eq!(seed.etag.as_deref(), Some(ETAG_VALUE));
    assert_eq!(seed.fetched_at, START);
}

#[tokio::test]
async fn stale_disk_cache_is_served_at_once_and_revalidated_with_etag() {
    let server = MockServer::start().await;
    serve_registry(&server).await;
    let dir = tempfile::tempdir().unwrap();
    let clock = FakeClock::at(START, 0);
    registry_at(&server, dir.path(), &clock)
        .registry()
        .await
        .unwrap();
    server.reset().await;
    Mock::given(method("GET"))
        .and(path(REGISTRY_PATH))
        .and(header("if-none-match", ETAG_VALUE))
        .respond_with(ResponseTemplate::new(304))
        .expect(1)
        .mount(&server)
        .await;
    clock.set(START + CACHE_TTL_SECONDS + 1);
    let reopened = registry_at(&server, dir.path(), &clock);
    assert_eq!(
        reopened.context_window("acme", "tiny-model").await,
        Some(8_000)
    );
    tokio::time::sleep(BACKGROUND_WAIT).await;
    let seed = load_seed(&dir.path().join("cache").join("models.json")).unwrap();
    assert_eq!(seed.fetched_at, START + CACHE_TTL_SECONDS + 1);
    server.verify().await;
}

#[tokio::test]
async fn failed_fetch_backs_off_for_five_minutes() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(500))
        .mount(&server)
        .await;
    let dir = tempfile::tempdir().unwrap();
    let clock = FakeClock::at(START, 0);
    let registry = registry_at(&server, dir.path(), &clock);
    assert!(registry.registry().await.is_none());
    assert!(registry.registry().await.is_none());
    assert_eq!(server.received_requests().await.unwrap().len(), 1);
    clock.set(START + RETRY_DELAY_SECONDS);
    assert!(registry.registry().await.is_none());
    assert_eq!(server.received_requests().await.unwrap().len(), 2);
}

#[test]
fn catalog_lists_and_filters_models() {
    let all = catalog_entries(&sample_registry(), "", 10);
    assert_eq!(all.len(), 2);
    let filtered = catalog_entries(&sample_registry(), "TINY", 10);
    assert_eq!(filtered.len(), 1);
    assert_eq!(filtered[0].id, "tiny-model");
    assert_eq!(filtered[0].context_window, Some(8_000));
    assert_eq!(filtered[0].output_usd_per_mtok, Some(0.4));
    assert_eq!(catalog_entries(&sample_registry(), "", 1).len(), 1);
}

#[test]
fn context_hints_fill_only_unset_models() {
    let mut models = vec![
        ModelSpec {
            model: "big-model".into(),
            ..ModelSpec::default()
        },
        ModelSpec {
            model: "tiny-model".into(),
            context_tokens: 1_234,
            ..ModelSpec::default()
        },
        ModelSpec {
            model: "gateway/big-model".into(),
            ..ModelSpec::default()
        },
        ModelSpec {
            model: "unknown".into(),
            ..ModelSpec::default()
        },
    ];
    fill_context_hints(&mut models, &sample_registry());
    let contexts: Vec<u32> = models.iter().map(|m| m.context_tokens).collect();
    assert_eq!(contexts, vec![64_000, 1_234, 64_000, 0]);
}

#[test]
fn registry_prices_replace_default_saving_prices() {
    let models = vec![
        ModelSpec {
            label: "Main".into(),
            model: "big-model".into(),
            ..ModelSpec::default()
        },
        ModelSpec {
            label: "Cheap".into(),
            model: "tiny-model".into(),
            ..ModelSpec::default()
        },
    ];
    let mut policy = SavingPolicy {
        cheap_model_label: "Cheap".into(),
        ..SavingPolicy::default()
    };
    apply_registry_prices(&mut policy, &models, &sample_registry());
    assert_eq!(policy.main_price.input_usd_per_mtok, 2.5);
    assert_eq!(policy.main_price.output_usd_per_mtok, 10.0);
    assert_eq!(policy.cheap_price.input_usd_per_mtok, 0.1);
}
