use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::lookup::is_valid_registry;
use super::port::{FetchOutcome, RegistryFetchPort, RegistryFuture};
use crate::scheduler::ClockPort;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RegistrySeed {
    pub registry: Value,
    pub etag: Option<String>,
    pub fetched_at: u64,
}

pub fn load_seed(path: &Path) -> Option<RegistrySeed> {
    let text = fs::read_to_string(path).ok()?;
    let seed: RegistrySeed = serde_json::from_str(&text).ok()?;
    is_valid_registry(&seed.registry).then_some(seed)
}

pub fn store_seed(path: &Path, seed: &RegistrySeed) -> std::io::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let text = serde_json::to_string(seed).map_err(std::io::Error::other)?;
    fs::write(path, text)
}

fn touch_seed(path: &Path, now: u64) -> std::io::Result<()> {
    let Some(mut seed) = load_seed(path) else {
        return Ok(());
    };
    seed.fetched_at = now;
    store_seed(path, &seed)
}

pub struct DiskBackedPort {
    inner: Arc<dyn RegistryFetchPort>,
    path: PathBuf,
    clock: Arc<dyn ClockPort>,
}

impl DiskBackedPort {
    pub fn new(
        inner: Arc<dyn RegistryFetchPort>,
        path: PathBuf,
        clock: Arc<dyn ClockPort>,
    ) -> Self {
        Self { inner, path, clock }
    }

    async fn fetch_and_persist(&self, etag: Option<&str>) -> Result<FetchOutcome, String> {
        let outcome = self.inner.fetch(etag).await?;
        let now = self.clock.now_unix();
        let persisted = match &outcome {
            FetchOutcome::Fresh { registry, etag } if is_valid_registry(registry) => store_seed(
                &self.path,
                &RegistrySeed {
                    registry: registry.clone(),
                    etag: etag.clone(),
                    fetched_at: now,
                },
            ),
            FetchOutcome::NotModified => touch_seed(&self.path, now),
            FetchOutcome::Fresh { .. } => Ok(()),
        };
        let _ = persisted;
        Ok(outcome)
    }
}

impl RegistryFetchPort for DiskBackedPort {
    fn fetch<'a>(&'a self, etag: Option<&'a str>) -> RegistryFuture<'a> {
        Box::pin(self.fetch_and_persist(etag))
    }
}
