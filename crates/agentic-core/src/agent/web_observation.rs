use std::time::Instant;

use super::harness_hooks::ToolTrace;
use super::observation_event::{Failure, Observation};
use crate::safety::fence_untrusted_content;

const ERROR_MARKER: &str = "' error: ";
const DEFAULT_KEY: &str = "web";
const UNAVAILABLE_MARKER: &str = "unavailable:";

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
    let trace = if report.contains(UNAVAILABLE_MARKER) {
        ToolTrace::Failed(key.clone(), report.clone())
    } else {
        ToolTrace::Succeeded(key.clone())
    };
    Observation::new(fence_untrusted_content(&key, &report), now).traced(trace)
}
