use std::collections::HashMap;
use std::sync::{Arc, Mutex, PoisonError};

use tokio::sync::{OwnedSemaphorePermit, Semaphore};

pub const DEFAULT_ENDPOINT_SLOTS: usize = Semaphore::MAX_PERMITS;
const MIN_ENDPOINT_SLOTS: usize = 1;

#[derive(Debug, Default)]
pub struct EndpointSlots {
    semaphores: Mutex<HashMap<String, Arc<Semaphore>>>,
}

impl EndpointSlots {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn set_capacity(&self, base_url: &str, slots: usize) {
        let semaphore = Arc::new(Semaphore::new(slots.max(MIN_ENDPOINT_SLOTS)));
        self.lock().insert(endpoint_key(base_url), semaphore);
    }

    pub async fn acquire(&self, base_url: &str) -> OwnedSemaphorePermit {
        let semaphore = self.semaphore_for(base_url);
        semaphore
            .acquire_owned()
            .await
            .expect("endpoint semaphores are never closed")
    }

    fn semaphore_for(&self, base_url: &str) -> Arc<Semaphore> {
        self.lock()
            .entry(endpoint_key(base_url))
            .or_insert_with(|| Arc::new(Semaphore::new(DEFAULT_ENDPOINT_SLOTS)))
            .clone()
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, HashMap<String, Arc<Semaphore>>> {
        self.semaphores
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }
}

fn endpoint_key(base_url: &str) -> String {
    base_url.trim_end_matches('/').to_string()
}
