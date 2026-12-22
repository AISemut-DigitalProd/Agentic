use std::collections::VecDeque;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use agentic_core::models_registry::{
    CACHE_TTL_SECONDS, FetchOutcome, ModelsRegistry, RETRY_DELAY_SECONDS, RegistryFetchPort,
    RegistryFuture,
};
use serde_json::{Value, json};

#[path = "support/fake_clock.rs"]
mod fake_clock;
use fake_clock::FakeClock;

const START: u64 = 1_000_000;
const SEEN_ETAG: &str = "etag-1";

struct ScriptedPort {
    script: Mutex<VecDeque<Result<FetchOutcome, String>>>,
    calls: AtomicUsize,
    etags: Mutex<Vec<Option<String>>>,
}

impl ScriptedPort {
    fn new(script: Vec<Result<FetchOutcome, String>>) -> Arc<Self> {
        Arc::new(Self {
            script: Mutex::new(script.into()),
            calls: AtomicUsize::new(0),
            etags: Mutex::new(Vec::new()),
        })
    }

    fn calls(&self) -> usize {
        self.calls.load(Ordering::SeqCst)
    }
}

impl RegistryFetchPort for ScriptedPort {
    fn fetch<'a>(&'a self, etag: Option<&'a str>) -> RegistryFuture<'a> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        self.etags.lock().unwrap().push(etag.map(str::to_string));
        let next = self
            .script
            .lock()
            .unwrap()
            .pop_front()
            .unwrap_or_else(|| Err("exhausted".to_string()));
        Box::pin(async move { next })
    }
}

fn catalog(context: u64) -> Value {
    json!({"openai": {"models": {"gpt-x": {"limit": {"context": context}}}}})
}

fn fresh(context: u64) -> Result<FetchOutcome, String> {
    Ok(FetchOutcome::Fresh {
        registry: catalog(context),
        etag: Some(SEEN_ETAG.to_string()),
    })
}

fn build(
    script: Vec<Result<FetchOutcome, String>>,
) -> (ModelsRegistry, Arc<ScriptedPort>, FakeClock) {
    let port = ScriptedPort::new(script);
    let clock = FakeClock::at(START, 0);
    let registry = ModelsRegistry::new(port.clone(), Arc::new(clock.clone()));
    (registry, port, clock)
}

async fn wait_for_calls(port: &ScriptedPort, expected: usize) {
    for _ in 0..200 {
        if port.calls() >= expected {
            tokio::time::sleep(Duration::from_millis(5)).await;
            return;
        }
        tokio::time::sleep(Duration::from_millis(5)).await;
    }
}

#[tokio::test]
async fn cold_start_fetches_once_and_resolves_context() {
    let (registry, port, _clock) = build(vec![fresh(128_000)]);
    assert_eq!(
        registry.context_window("openai", "gpt-x").await,
        Some(128_000)
    );
    assert_eq!(registry.context_window("openai", "missing").await, None);
    assert_eq!(registry.context_window("nobody", "gpt-x").await, None);
    assert_eq!(port.calls(), 1);
}

#[tokio::test]
async fn stale_cache_is_served_while_refreshing_in_background() {
    let (registry, port, clock) = build(vec![fresh(1000), fresh(2000)]);
    assert_eq!(registry.context_window("openai", "gpt-x").await, Some(1000));
    clock.set(START + CACHE_TTL_SECONDS + 1);
    assert_eq!(registry.context_window("openai", "gpt-x").await, Some(1000));
    wait_for_calls(&port, 2).await;
    assert_eq!(registry.context_window("openai", "gpt-x").await, Some(2000));
    assert_eq!(port.calls(), 2);
}

#[tokio::test]
async fn not_modified_reuses_cache_and_sends_etag() {
    let (registry, port, clock) = build(vec![fresh(1000), Ok(FetchOutcome::NotModified)]);
    registry.registry().await;
    clock.set(START + CACHE_TTL_SECONDS + 1);
    registry.registry().await;
    wait_for_calls(&port, 2).await;
    assert_eq!(
        port.etags
            .lock()
            .unwrap()
            .last()
            .cloned()
            .flatten()
            .as_deref(),
        Some(SEEN_ETAG)
    );
    registry.registry().await;
    assert_eq!(port.calls(), 2);
    assert_eq!(registry.context_window("openai", "gpt-x").await, Some(1000));
}

#[tokio::test]
async fn failure_arms_backoff_until_retry_delay_passes() {
    let (registry, port, clock) = build(vec![Err("down".to_string()), fresh(500)]);
    assert!(registry.registry().await.is_none());
    assert!(registry.registry().await.is_none());
    assert_eq!(port.calls(), 1);
    clock.set(START + RETRY_DELAY_SECONDS + 1);
    assert!(registry.registry().await.is_some());
    assert_eq!(port.calls(), 2);
}

#[tokio::test]
async fn force_refresh_bypasses_backoff_and_cache() {
    let (registry, port, _clock) = build(vec![Err("down".to_string()), fresh(700)]);
    assert!(registry.registry().await.is_none());
    assert!(registry.force_refresh().await.is_some());
    assert_eq!(port.calls(), 2);
}

#[tokio::test]
async fn invalid_payload_is_rejected() {
    let empty = Ok(FetchOutcome::Fresh {
        registry: json!({}),
        etag: None,
    });
    let (registry, _port, _clock) = build(vec![empty]);
    assert!(registry.registry().await.is_none());
}

#[tokio::test]
async fn failed_refresh_keeps_serving_stale_cache() {
    let (registry, port, clock) = build(vec![fresh(1000), Err("down".to_string())]);
    registry.registry().await;
    clock.set(START + CACHE_TTL_SECONDS + 1);
    assert_eq!(registry.context_window("openai", "gpt-x").await, Some(1000));
    wait_for_calls(&port, 2).await;
    assert_eq!(registry.context_window("openai", "gpt-x").await, Some(1000));
    assert_eq!(port.calls(), 2);
}
