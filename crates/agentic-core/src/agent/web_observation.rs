use std::time::Instant;

use super::observation_event::{Failure, Observation};
use crate::safety::fence_untrusted_content;

const ERROR_MARKER: &str = "' error: ";
const DEFAULT_KEY: &str = "web";

pub fn web_observation(report: String, now: Instant) -> Observation {
    let key = report
        .split_whitespace()
        .next()
        .unwrap_or(DEFAULT_KEY)
        .to_string();
    if report.contains(ERROR_MARKER) {
        let failure = Failure {
            key,
            detail: report.clone(),
        };
        return Observation::new(report, now).failed(Some(failure));
    }
    Observation::new(fence_untrusted_content(&key, &report), now)
}
