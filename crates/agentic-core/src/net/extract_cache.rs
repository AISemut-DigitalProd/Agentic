use std::fs;
use std::future::Future;
use std::path::PathBuf;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde_json::{Value, json};
use url::Url;

use super::cache_key::{extract_digest, host_slug};
use super::flight_locks::FlightLocks;
use super::local_host::is_local_url;
use crate::settings::{AppPaths, create_private_dir, write_private};

pub const EXTRACT_CACHE_TTL: Duration = Duration::from_secs(60 * 60);
pub const MAX_CACHED_EXTRACT_BYTES: usize = 256 * 1024;
const EXTRACT_CACHE_DIR: &str = "extract-cache";
const ENTRY_SUFFIX: &str = ".cache.json";
const EMPTY_HOST: &str = "";

pub fn extract_cache_dir(paths: &AppPaths) -> PathBuf {
    paths.data_dir.join(EXTRACT_CACHE_DIR)
}

fn now_seconds() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_secs())
}

pub struct ExtractCache {
    dir: PathBuf,
    ttl: Duration,
    flights: FlightLocks,
}

impl ExtractCache {
    pub fn new(dir: PathBuf, ttl: Duration) -> Self {
        Self {
            dir,
            ttl,
            flights: FlightLocks::default(),
        }
    }

    fn entry_path(&self, url: &str) -> PathBuf {
        let host = Url::parse(url)
            .ok()
            .and_then(|parsed| parsed.host_str().map(str::to_string))
            .unwrap_or_else(|| EMPTY_HOST.to_string());
        let name = format!("{}-{}{ENTRY_SUFFIX}", host_slug(&host), extract_digest(url));
        self.dir.join(name)
    }

    pub async fn get_or_fetch<F, Fut>(&self, url: &str, fetch: F) -> Result<String, String>
    where
        F: FnOnce() -> Fut,
        Fut: Future<Output = Result<String, String>>,
    {
        if let Some(hit) = self.get(url) {
            return Ok(hit);
        }
        self.flights
            .run(url, || async {
                if let Some(hit) = self.get(url) {
                    return Ok(hit);
                }
                let page = fetch().await?;
                self.put(url, &page);
                Ok(page)
            })
            .await
    }

    pub fn get(&self, url: &str) -> Option<String> {
        if is_local_url(url) {
            return None;
        }
        let text = fs::read_to_string(self.entry_path(url)).ok()?;
        let entry: Value = serde_json::from_str(&text).ok()?;
        if entry["url"].as_str()? != url || entry["expires"].as_u64()? <= now_seconds() {
            return None;
        }
        entry["body"].as_str().map(str::to_string)
    }

    pub fn put(&self, url: &str, body: &str) {
        if is_local_url(url) || body.trim().is_empty() || body.len() > MAX_CACHED_EXTRACT_BYTES {
            return;
        }
        let expires = now_seconds() + self.ttl.as_secs();
        let entry = json!({"url": url, "expires": expires, "body": body});
        if create_private_dir(&self.dir).is_ok() {
            write_private(&self.entry_path(url), &entry.to_string()).ok();
        }
    }
}
