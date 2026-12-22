use std::collections::BTreeMap;
use std::path::PathBuf;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde_json::{Value, json};

use crate::settings::AppPaths;

pub const OSV_CACHE_TTL: Duration = Duration::from_secs(3600);
const OSV_CACHE_FILE: &str = "osv-cache.json";
const CACHE_VERSION: u64 = 1;
const MAX_ENTRIES: usize = 256;

pub fn cache_file(paths: &AppPaths) -> PathBuf {
    paths.data_dir.join(OSV_CACHE_FILE)
}

fn now_seconds() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_secs())
}

pub struct OsvCache {
    path: PathBuf,
    ttl: Duration,
}

impl OsvCache {
    pub fn new(path: PathBuf, ttl: Duration) -> Self {
        Self { path, ttl }
    }

    fn load(&self) -> BTreeMap<String, Value> {
        let now = now_seconds();
        std::fs::read_to_string(&self.path)
            .ok()
            .and_then(|text| serde_json::from_str::<Value>(&text).ok())
            .and_then(|root| root.get("entries").and_then(Value::as_object).cloned())
            .map(|entries| {
                entries
                    .into_iter()
                    .filter(|(_, entry)| entry["expires"].as_u64().is_some_and(|at| at > now))
                    .collect()
            })
            .unwrap_or_default()
    }

    pub fn get(&self, key: &str) -> Option<Option<String>> {
        let entry = self.load().remove(key)?;
        Some(entry["blocked"].as_str().map(String::from))
    }

    pub fn put(&self, key: &str, blocked: Option<&str>) {
        let mut entries = self.load();
        let expires = now_seconds() + self.ttl.as_secs();
        entries.insert(key.into(), json!({"expires": expires, "blocked": blocked}));
        while entries.len() > MAX_ENTRIES {
            let Some(oldest) = entries.keys().next().cloned() else {
                break;
            };
            entries.remove(&oldest);
        }
        let root = json!({"version": CACHE_VERSION, "entries": entries});
        if let Some(parent) = self.path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let _ = std::fs::write(&self.path, root.to_string());
    }
}
