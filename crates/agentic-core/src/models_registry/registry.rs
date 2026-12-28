use std::sync::{Arc, Mutex, MutexGuard};

use serde_json::Value;
use tokio::sync::Mutex as AsyncMutex;

use super::disk::RegistrySeed;
use super::lookup::context_window_from;
use super::port::RegistryFetchPort;
use super::state::RegistryState;
use crate::scheduler::ClockPort;

struct Inner {
    port: Arc<dyn RegistryFetchPort>,
    clock: Arc<dyn ClockPort>,
    state: Mutex<RegistryState>,
    foreground_gate: AsyncMutex<()>,
}

impl Inner {
    fn state(&self) -> MutexGuard<'_, RegistryState> {
        self.state
            .lock()
            .unwrap_or_else(|poison| poison.into_inner())
    }

    async fn refresh(&self) -> bool {
        let etag = self.state().etag.clone();
        let result = self.port.fetch(etag.as_deref()).await;
        let now = self.clock.now_unix();
        self.state().apply(result, now)
    }
}

#[derive(Clone)]
pub struct ModelsRegistry {
    inner: Arc<Inner>,
}

impl ModelsRegistry {
    pub fn new(port: Arc<dyn RegistryFetchPort>, clock: Arc<dyn ClockPort>) -> Self {
        Self::with_state(port, clock, RegistryState::default())
    }

    pub fn seeded(
        port: Arc<dyn RegistryFetchPort>,
        clock: Arc<dyn ClockPort>,
        seed: RegistrySeed,
    ) -> Self {
        let state = RegistryState {
            cache: Some(seed.registry),
            etag: seed.etag,
            fetched_at: Some(seed.fetched_at),
            ..RegistryState::default()
        };
        Self::with_state(port, clock, state)
    }

    fn with_state(
        port: Arc<dyn RegistryFetchPort>,
        clock: Arc<dyn ClockPort>,
        state: RegistryState,
    ) -> Self {
        Self {
            inner: Arc::new(Inner {
                port,
                clock,
                state: Mutex::new(state),
                foreground_gate: AsyncMutex::new(()),
            }),
        }
    }

    pub async fn registry(&self) -> Option<Value> {
        let now = self.inner.clock.now_unix();
        {
            let mut state = self.inner.state();
            if state.is_fresh(now) {
                return state.cache.clone();
            }
            if state.cache.is_some() {
                self.start_background_refresh(&mut state, now);
                return state.cache.clone();
            }
        }
        self.foreground_fetch().await
    }

    pub async fn force_refresh(&self) -> Option<Value> {
        let _gate = self.inner.foreground_gate.lock().await;
        self.inner.refresh().await;
        self.inner.state().cache.clone()
    }

    pub async fn context_window(&self, provider: &str, model: &str) -> Option<u64> {
        let registry = self.registry().await?;
        context_window_from(&registry, provider, model)
    }

    fn start_background_refresh(&self, state: &mut RegistryState, now: u64) {
        if state.refreshing || state.in_backoff(now) {
            return;
        }
        state.refreshing = true;
        let inner = Arc::clone(&self.inner);
        tokio::spawn(async move {
            inner.refresh().await;
            inner.state().refreshing = false;
        });
    }

    async fn foreground_fetch(&self) -> Option<Value> {
        let _gate = self.inner.foreground_gate.lock().await;
        let now = self.inner.clock.now_unix();
        {
            let state = self.inner.state();
            if state.cache.is_some() || state.in_backoff(now) {
                return state.cache.clone();
            }
        }
        self.inner.refresh().await;
        self.inner.state().cache.clone()
    }
}
