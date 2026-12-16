use std::time::Duration;

use serde_json::Value;

const BATCH_MAX_STEPS: u64 = 10;
const BATCH_DEFAULT_DELAY_MS: u64 = 350;
const BATCH_MIN_DELAY_MS: u64 = 80;
const BATCH_MAX_DELAY_MS: u64 = 3000;
const BATCH_SETTLE_MS: u64 = 700;
const BATCH_CAP_MS: u64 = 15_000;
const QUICK_WAIT_MS: u64 = 600;
const DRAG_WAIT_MS: u64 = 1200;
const DEFAULT_WAIT_MS: u64 = 1100;
const WAIT_SELECTOR_DEFAULT_MS: u64 = 8000;
const WAIT_SELECTOR_SLACK_MS: u64 = 600;
const JS_ERROR: &str = "js error";
const ERROR_PREFIX: &str = "error";
const FAILURE_MARKERS: [&str; 2] = ["not found", "overlay"];

pub fn action_wait(name: &str, action: &Value) -> Duration {
    let millis = match name {
        "batch" => batch_wait_ms(action),
        "eval_js" | "hover" | "scroll" => QUICK_WAIT_MS,
        "drag" => DRAG_WAIT_MS,
        "wait_selector" => {
            action["ms"].as_u64().unwrap_or(WAIT_SELECTOR_DEFAULT_MS) + WAIT_SELECTOR_SLACK_MS
        }
        _ => DEFAULT_WAIT_MS,
    };
    Duration::from_millis(millis)
}

fn batch_wait_ms(action: &Value) -> u64 {
    let steps = action["steps"]
        .as_array()
        .map_or(1, |steps| steps.len() as u64)
        .min(BATCH_MAX_STEPS);
    let delay = action["delay_ms"]
        .as_u64()
        .unwrap_or(BATCH_DEFAULT_DELAY_MS)
        .clamp(BATCH_MIN_DELAY_MS, BATCH_MAX_DELAY_MS);
    (steps * delay + BATCH_SETTLE_MS).min(BATCH_CAP_MS)
}

pub fn is_failed_snippet(snippet: &str) -> bool {
    snippet == JS_ERROR
        || snippet.starts_with(ERROR_PREFIX)
        || FAILURE_MARKERS
            .iter()
            .any(|marker| snippet.contains(marker))
}

pub fn logs_snippet(name: &str, snippet: &str) -> bool {
    name == "eval_js"
        || name == "batch"
        || snippet.starts_with(ERROR_PREFIX)
        || FAILURE_MARKERS
            .iter()
            .any(|marker| snippet.contains(marker))
}
