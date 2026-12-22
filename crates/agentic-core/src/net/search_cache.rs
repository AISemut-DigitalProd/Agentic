use std::collections::HashMap;
use std::future::Future;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use tokio::time::Instant;

pub const SEARCH_CACHE_TTL: Duration = Duration::from_secs(20 * 60);
const FLIGHT_HOLDERS_WHEN_IDLE: usize = 2;

type Entries = HashMap<String, (Instant, Vec<String>)>;
type Flights = HashMap<String, Arc<tokio::sync::Mutex<()>>>;

pub struct SearchCache {
    ttl: Duration,
    entries: Mutex<Entries>,
    flights: Mutex<Flights>,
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
            flights: Mutex::default(),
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
        let flight = self.flight(key);
        let guard = flight.lock().await;
        let outcome = match self.fresh(key) {
            Some(hit) => Ok(hit),
            None => self.fetch_and_store(key, fetch).await,
        };
        drop(guard);
        self.release(key, flight);
        outcome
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

    fn flight(&self, key: &str) -> Arc<tokio::sync::Mutex<()>> {
        let mut flights = self
            .flights
            .lock()
            .unwrap_or_else(|error| error.into_inner());
        Arc::clone(flights.entry(key.to_string()).or_default())
    }

    fn release(&self, key: &str, flight: Arc<tokio::sync::Mutex<()>>) {
        let mut flights = self
            .flights
            .lock()
            .unwrap_or_else(|error| error.into_inner());
        if Arc::strong_count(&flight) <= FLIGHT_HOLDERS_WHEN_IDLE {
            flights.remove(key);
        }
    }
}
