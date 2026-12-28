use std::collections::HashMap;
use std::future::Future;
use std::sync::{Arc, Mutex};

const FLIGHT_HOLDERS_WHEN_IDLE: usize = 2;

type Flight = Arc<tokio::sync::Mutex<()>>;

#[derive(Default)]
pub struct FlightLocks {
    flights: Mutex<HashMap<String, Flight>>,
}

impl FlightLocks {
    pub async fn run<T, F, Fut>(&self, key: &str, work: F) -> T
    where
        F: FnOnce() -> Fut,
        Fut: Future<Output = T>,
    {
        let flight = self.flight(key);
        let guard = flight.lock().await;
        let outcome = work().await;
        drop(guard);
        self.release(key, flight);
        outcome
    }

    fn flight(&self, key: &str) -> Flight {
        let mut flights = self
            .flights
            .lock()
            .unwrap_or_else(|error| error.into_inner());
        Arc::clone(flights.entry(key.to_string()).or_default())
    }

    fn release(&self, key: &str, flight: Flight) {
        let mut flights = self
            .flights
            .lock()
            .unwrap_or_else(|error| error.into_inner());
        if Arc::strong_count(&flight) <= FLIGHT_HOLDERS_WHEN_IDLE {
            flights.remove(key);
        }
    }
}
