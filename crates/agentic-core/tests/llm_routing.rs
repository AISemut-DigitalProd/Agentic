use std::time::Instant;

use agentic_core::agent::screenshot_observation;
use agentic_core::llm::{
    CircuitBreaker, ErrorKind, ModelSpec, RoundRobinCursor, SwitchMode, build_attempt_order,
    messages_need_vision, route_models,
};
use serde_json::json;

fn text_model(label: &str) -> ModelSpec {
    ModelSpec {
        label: label.into(),
        base_url: format!("http://{label}/v1"),
        model: format!("text-{label}"),
        ..Default::default()
    }
}

fn vision_model(label: &str) -> ModelSpec {
    ModelSpec {
        vision: true,
        ..text_model(label)
    }
}

fn three_models() -> Vec<ModelSpec> {
    vec![text_model("a"), text_model("b"), text_model("c")]
}

fn order(
    models: &[ModelSpec],
    priority: usize,
    mode: SwitchMode,
    cursor: &RoundRobinCursor,
) -> Vec<usize> {
    build_attempt_order(
        models,
        priority,
        mode,
        &CircuitBreaker::new(),
        cursor,
        Instant::now(),
    )
}

#[test]
fn switch_mode_parses_known_names() {
    assert_eq!(SwitchMode::parse("round_robin"), SwitchMode::RoundRobin);
    assert_eq!(SwitchMode::parse(" priority "), SwitchMode::Priority);
    assert_eq!(SwitchMode::parse("x"), SwitchMode::PriorityRoundRobin);
}

#[test]
fn priority_keeps_declared_order() {
    let cursor = RoundRobinCursor::default();
    assert_eq!(
        order(&three_models(), 0, SwitchMode::Priority, &cursor),
        [0, 1, 2]
    );
}

#[test]
fn round_robin_rotates_everything() {
    let cursor = RoundRobinCursor::default();
    let models = three_models();
    assert_eq!(
        order(&models, 0, SwitchMode::RoundRobin, &cursor),
        [0, 1, 2]
    );
    assert_eq!(
        order(&models, 0, SwitchMode::RoundRobin, &cursor),
        [1, 2, 0]
    );
}

#[test]
fn priority_round_robin_rotates_only_the_tail() {
    let cursor = RoundRobinCursor::default();
    let models = three_models();
    let first = order(&models, 1, SwitchMode::PriorityRoundRobin, &cursor);
    let second = order(&models, 1, SwitchMode::PriorityRoundRobin, &cursor);
    assert_eq!(first, [0, 1, 2]);
    assert_eq!(second, [0, 2, 1]);
}

#[test]
fn open_circuits_are_skipped_unless_all_open() {
    let models = three_models();
    let mut breaker = CircuitBreaker::new();
    let now = Instant::now();
    let cursor = RoundRobinCursor::default();
    breaker.record_failure(&models[0].key(), ErrorKind::PermanentModel, now);
    let partial = build_attempt_order(&models, 0, SwitchMode::Priority, &breaker, &cursor, now);
    assert_eq!(partial, [1, 2]);
    for model in &models {
        breaker.record_failure(&model.key(), ErrorKind::PermanentModel, now);
    }
    let all_open = build_attempt_order(&models, 0, SwitchMode::Priority, &breaker, &cursor, now);
    assert_eq!(all_open, [0, 1, 2]);
}

#[test]
fn image_messages_prefer_vision_models() {
    let messages = vec![
        json!({"role":"user","content":[{"type":"image_url","image_url":{"url":"data:image/png;base64,AA"}}]}),
    ];
    assert!(messages_need_vision(&messages));
    let routed = route_models(&[text_model("a"), vision_model("b")], &messages, "");
    assert_eq!(routed[0].label, "b");
}

#[test]
fn auxiliary_label_wins_for_images() {
    let messages = vec![json!({"role":"user","content":"data:image/png;base64,AA"})];
    let routed = route_models(&[vision_model("a"), vision_model("aux")], &messages, "aux");
    assert_eq!(routed[0].label, "aux");
}

#[test]
fn small_context_models_move_back_for_long_prompts() {
    let long_text = "x".repeat(200_000);
    let messages = vec![json!({"role":"user","content":long_text})];
    let small = ModelSpec {
        context_tokens: 8_000,
        ..text_model("small")
    };
    let big = ModelSpec {
        context_tokens: 262_144,
        ..text_model("big")
    };
    let routed = route_models(&[small, big], &messages, "");
    assert_eq!(routed[0].label, "big");
}

#[test]
fn image_attachment_routes_to_vision_model() {
    let observation = screenshot_observation("/tmp/step.png", Some("AAAA".into()));
    let messages = vec![
        json!({"role": "tool", "tool_call_id": "call_0", "content": observation.text}),
        json!({"role": "user", "content": observation.attachments}),
    ];
    assert!(messages_need_vision(&messages));
    let routed = route_models(&[text_model("a"), vision_model("b")], &messages, "");
    assert_eq!(routed[0].label, "b");
}
