#![allow(dead_code)]

use std::sync::Arc;

use agentic_core::parental::{ParentalService, SECS_PER_DAY};
use agentic_core::settings::AppPaths;
use serde_json::Value;
use tempfile::TempDir;

use super::fake_clock::FakeClock;

pub const PIN: &str = "4827";
pub const NOW: u64 = 5 * SECS_PER_DAY + 10 * 3600;

pub struct Fixture {
    pub _root: TempDir,
    pub paths: AppPaths,
    pub service: ParentalService,
    pub clock: FakeClock,
}

pub fn child_service() -> Fixture {
    let root = TempDir::new().unwrap();
    let paths = AppPaths::at(root.path());
    let clock = FakeClock::at(NOW, 0);
    let service = ParentalService::open(&paths, Arc::new(clock.clone()));
    service.setup(PIN).unwrap();
    service.lock().unwrap();
    Fixture {
        _root: root,
        paths,
        service,
        clock,
    }
}

pub fn unlock_and_patch(fixture: &Fixture, patch: Value) {
    fixture.service.unlock(PIN).unwrap();
    fixture.service.save_policy(&patch).unwrap();
    fixture.service.lock().unwrap();
}
