use std::time::Duration;

use app::agent_host::{action_wait, is_failed_snippet};
use serde_json::json;

fn millis(name: &str, action: serde_json::Value) -> Duration {
    action_wait(name, &action)
}

#[test]
fn batch_wait_scales_with_steps_and_is_capped() {
    let three = json!({"steps": [{}, {}, {}], "delay_ms": 350});
    assert_eq!(millis("batch", three), Duration::from_millis(1750));
    let many: Vec<_> = (0..20).map(|_| json!({})).collect();
    let slow = json!({"steps": many, "delay_ms": 5000});
    assert_eq!(millis("batch", slow), Duration::from_millis(15_000));
}

#[test]
fn per_action_waits_match_mochi() {
    assert_eq!(millis("eval_js", json!({})), Duration::from_millis(600));
    assert_eq!(millis("hover", json!({})), Duration::from_millis(600));
    assert_eq!(millis("scroll", json!({})), Duration::from_millis(600));
    assert_eq!(millis("drag", json!({})), Duration::from_millis(1200));
    assert_eq!(millis("click", json!({})), Duration::from_millis(1100));
    assert_eq!(
        millis("wait_selector", json!({})),
        Duration::from_millis(8600)
    );
    assert_eq!(
        millis("wait_selector", json!({"ms": 500})),
        Duration::from_millis(1100)
    );
}

#[test]
fn failed_snippets_are_detected() {
    assert!(is_failed_snippet("js error"));
    assert!(is_failed_snippet("error: x"));
    assert!(is_failed_snippet("element not found"));
    assert!(is_failed_snippet("clicked overlay <div> above e3"));
    assert!(!is_failed_snippet("clicked e3"));
}
