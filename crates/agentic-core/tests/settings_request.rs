use agentic_core::llm::{
    MODEL_NOT_CONFIGURED_ERROR, ModelSpec, SwitchMode, configured_models, resolve_models,
};
use agentic_core::settings::{AgentSettings, chat_request_template};
use serde_json::json;
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

fn named(label: &str) -> ModelSpec {
    ModelSpec {
        label: label.into(),
        model: format!("m-{label}"),
        ..Default::default()
    }
}

#[test]
fn priority_models_come_first_in_priority_order() {
    let settings = AgentSettings {
        agent_priority: vec!["C".into(), "A".into()],
        ai_switch_mode: "round_robin".into(),
        agent_reasoning_effort: "high".into(),
        ..AgentSettings::default()
    };
    let request =
        chat_request_template(&settings, vec![named("A"), named("B"), named("C")], vec![]);
    let labels: Vec<&str> = request.models.iter().map(|m| m.label.as_str()).collect();
    assert_eq!(labels, ["C", "A", "B"]);
    assert_eq!(request.priority_count, 2);
    assert_eq!(request.mode, SwitchMode::RoundRobin);
    assert_eq!(request.global_effort, Some("high"));
}

#[tokio::test]
async fn resolve_fills_empty_model_id_and_drops_unreachable() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/v1/models"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"data": [{"id": "qwen3"}]})))
        .mount(&server)
        .await;
    let reachable = ModelSpec {
        label: "Q".into(),
        base_url: format!("{}/v1", server.uri()),
        ..Default::default()
    };
    let unreachable = ModelSpec {
        label: "Down".into(),
        base_url: "http://127.0.0.1:9/v1".into(),
        ..Default::default()
    };
    let resolved = resolve_models(&reqwest::Client::new(), vec![reachable, unreachable]).await;
    assert_eq!(resolved.len(), 1);
    assert_eq!(resolved[0].model, "qwen3");
}

#[test]
fn default_settings_report_model_not_configured() {
    let outcome = configured_models(AgentSettings::default().models);
    assert_eq!(outcome, Err(MODEL_NOT_CONFIGURED_ERROR));
}

#[test]
fn unconfigured_entries_are_dropped_next_to_configured_ones() {
    let ready = ModelSpec {
        label: "Ready".into(),
        base_url: "http://127.0.0.1:9/v1".into(),
        ..Default::default()
    };
    let kept = configured_models(vec![named("Empty"), ready]).unwrap();
    assert_eq!(kept.len(), 1);
    assert_eq!(kept[0].label, "Ready");
}
