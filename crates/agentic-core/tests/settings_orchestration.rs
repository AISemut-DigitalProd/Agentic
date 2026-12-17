use agentic_core::llm::ModelSpec;
use agentic_core::settings::{AgentSettings, normalize_orchestration_mode};

fn model(label: &str) -> ModelSpec {
    ModelSpec {
        label: label.into(),
        ..ModelSpec::default()
    }
}

fn settings() -> AgentSettings {
    AgentSettings {
        models: vec![model("a"), model("b"), model("c")],
        agent_priority: vec!["b".into()],
        ..AgentSettings::default()
    }
}

fn labels(models: &[ModelSpec]) -> Vec<&str> {
    models.iter().map(|model| model.label.as_str()).collect()
}

#[test]
fn orchestration_mode_normalizes_to_single_or_orchestrator() {
    assert_eq!(
        normalize_orchestration_mode("  ORCHESTRATOR "),
        "orchestrator"
    );
    assert_eq!(normalize_orchestration_mode("bogus"), "single");
    let defaults = AgentSettings::default();
    assert_eq!(defaults.agent_orchestration_mode, "single");
    assert!(!defaults.orchestration_enabled());
    let legacy: AgentSettings = serde_json::from_str("{}").unwrap();
    assert_eq!(legacy.agent_orchestration_mode, "single");
}

#[test]
fn orchestrator_prefers_the_explicit_model_then_priority() {
    let mut settings = settings();
    assert_eq!(labels(&settings.orchestrator_models()), ["b", "a", "c"]);
    settings.agent_orchestrator_model = "c".into();
    assert_eq!(settings.orchestrator_label(), "c");
}

#[test]
fn workers_rotate_without_the_orchestrator_and_keep_it_as_last_resort() {
    let settings = settings();
    assert_eq!(labels(&settings.worker_models(None, 0)), ["a", "c", "b"]);
    assert_eq!(labels(&settings.worker_models(None, 1)), ["c", "a", "b"]);
    assert_eq!(
        labels(&settings.worker_models(Some("c"), 0)),
        ["c", "a", "b"]
    );
    let solo = AgentSettings {
        models: vec![model("only")],
        ..AgentSettings::default()
    };
    assert_eq!(labels(&solo.worker_models(None, 3)), ["only"]);
}
