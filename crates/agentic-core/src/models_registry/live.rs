use std::path::PathBuf;
use std::sync::Arc;

use super::disk::{DiskBackedPort, load_seed};
use super::http::HttpRegistryPort;
use super::registry::ModelsRegistry;
use crate::scheduler::ClockPort;

pub fn open_models_registry(
    http: reqwest::Client,
    url: &str,
    cache_file: PathBuf,
    clock: Arc<dyn ClockPort>,
) -> ModelsRegistry {
    let seed = load_seed(&cache_file);
    let remote = Arc::new(HttpRegistryPort::new(http, url));
    let port = Arc::new(DiskBackedPort::new(remote, cache_file, clock.clone()));
    match seed {
        Some(seed) => ModelsRegistry::seeded(port, clock, seed),
        None => ModelsRegistry::new(port, clock),
    }
}
