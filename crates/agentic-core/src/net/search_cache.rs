use std::collections::HashMap;
use std::future::Future;
use std::sync::Mutex;
use std::time::Duration;

use tokio::time::Instant;

use super::flight_locks::FlightLocks;

pub const SEARCH_CACHE_TTL: Duration = Duration::from_secs(20 * 60);

type Entries = HashMap<String, (Instant, Vec<String>)>;

pub struct SearchCache {
    ttl: Duration,
    entries: Mutex<Entries>,
    flights: FlightLocks,
}

impl Default for SearchCache {
    fn default() -> Self {
        Self::new(SEARCH_CACHE_TTL)
    }
}

impl SearchCache {
    pub fn new(ttl: Duration) -> Self {
        Self {
            ttl,
            entries: Mutex::default(),
            flights: FlightLocks::default(),
        }
    }

    pub async fn get_or_fetch<F, Fut>(&self, key: &str, fetch: F) -> Result<Vec<String>, String>
    where
        F: FnOnce() -> Fut,
        Fut: Future<Output = Result<Vec<String>, String>>,
    {
        if let Some(hit) = self.fresh(key) {
            return Ok(hit);
        }
        self.flights
            .run(key, || async {
                match self.fresh(key) {
                    Some(hit) => Ok(hit),
                    None => self.fetch_and_store(key, fetch).await,
                }
            })
            .await
    }

    async fn fetch_and_store<F, Fut>(&self, key: &str, fetch: F) -> Result<Vec<String>, String>
    where
        F: FnOnce() -> Fut,
        Fut: Future<Output = Result<Vec<String>, String>>,
    {
        let results = fetch().await?;
        let now = Instant::now();
        let mut entries = self
            .entries
            .lock()
            .unwrap_or_else(|error| error.into_inner());
        entries.retain(|_, (stored, _)| now.duration_since(*stored) < self.ttl);
        entries.insert(key.to_string(), (now, results.clone()));
        Ok(results)
    }

    fn fresh(&self, key: &str) -> Option<Vec<String>> {
        let entries = self
            .entries
            .lock()
            .unwrap_or_else(|error| error.into_inner());
        let (stored, results) = entries.get(key)?;
        (stored.elapsed() < self.ttl).then(|| results.clone())
    }
}
