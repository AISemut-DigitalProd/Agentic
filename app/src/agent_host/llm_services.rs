use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use agentic_core::llm::{CONNECT_TIMEOUT, ModelSpec, SavingPolicy, SavingsTracker};
use agentic_core::models_registry::{
    MODELS_DEV_URL, ModelsRegistry, apply_registry_prices, fill_context_hints, open_models_registry,
};
use agentic_core::scheduler::UtcClock;
use agentic_core::settings::{AgentSettings, AppPaths, saving_policy};
use serde_json::Value;

const REGISTRY_WAIT: Duration = Duration::from_secs(4);

#[derive(Default)]
pub struct LlmServices {
    tracker: SavingsTracker,
    registry: Mutex<Option<ModelsRegistry>>,
    snapshot: Mutex<Option<Value>>,
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

impl LlmServices {
    pub fn tracker(&self) -> SavingsTracker {
        self.tracker.clone()
    }

    pub fn registry(&self, paths: &AppPaths) -> ModelsRegistry {
        lock(&self.registry)
            .get_or_insert_with(|| {
                let http = reqwest::Client::builder()
                    .connect_timeout(CONNECT_TIMEOUT)
                    .build()
                    .unwrap_or_default();
                open_models_registry(
                    http,
                    MODELS_DEV_URL,
                    paths.models_registry_file(),
                    Arc::new(UtcClock),
                )
            })
            .clone()
    }

    pub fn policy_for(&self, settings: &AgentSettings, models: &[ModelSpec]) -> SavingPolicy {
        let mut policy = saving_policy(settings);
        if let Some(snapshot) = lock(&self.snapshot).as_ref() {
            apply_registry_prices(&mut policy, models, snapshot);
        }
        policy
    }

    pub async fn prepare_models(&self, paths: &AppPaths, models: &mut [ModelSpec]) {
        let registry = self.registry(paths);
        let waited = tokio::time::timeout(REGISTRY_WAIT, registry.registry()).await;
        let Ok(Some(snapshot)) = waited else {
            return;
        };
        fill_context_hints(models, &snapshot);
        *lock(&self.snapshot) = Some(snapshot);
    }
}
