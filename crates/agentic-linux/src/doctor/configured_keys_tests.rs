use agentic_core::llm::{KeyPoolConfig, ModelSpec};
use agentic_core::settings::{AgentSettings, Secrets};

use super::configured_key_statuses;

fn model(label: &str, api_key: &str) -> ModelSpec {
    ModelSpec {
        label: label.to_string(),
        base_url: "https://example.test/v1".to_string(),
        model: "m".to_string(),
        api_key: api_key.to_string(),
        ..Default::default()
    }
}

fn settings_with(models: Vec<ModelSpec>) -> AgentSettings {
    AgentSettings {
        models,
        ..Default::default()
    }
}

#[test]
fn reports_a_primary_key_for_each_model_that_has_one() {
    let settings = settings_with(vec![
        model("a", "sk-aaaaaaaaaaaaaaaa"),
        model("b", ""),
        model("c", "sk-cccccccccccccccc"),
    ]);
    let statuses = configured_key_statuses(&settings, &Secrets::default());
    assert_eq!(statuses.len(), 2);
}

#[test]
fn reports_nothing_when_no_model_has_a_key() {
    let settings = settings_with(vec![model("a", "")]);
    assert!(configured_key_statuses(&settings, &Secrets::default()).is_empty());
}

#[test]
fn pooled_model_reports_pool_keys_instead_of_a_duplicate_primary() {
    let mut secrets = Secrets::default();
    secrets.set("extra".to_string(), "sk-extraextraextra".to_string());
    let mut settings = settings_with(vec![model("a", "sk-aaaaaaaaaaaaaaaa")]);
    let mut pool = std::collections::BTreeMap::new();
    pool.insert("a".to_string(), vec!["extra".to_string()]);
    settings.agent_key_pool = KeyPoolConfig(pool);
    let statuses = configured_key_statuses(&settings, &secrets);
    assert_eq!(statuses.len(), 2);
}

#[test]
fn masked_output_never_contains_the_full_key() {
    let settings = settings_with(vec![model("a", "sk-aaaaaaaaaaaaaaaa")]);
    let statuses = configured_key_statuses(&settings, &Secrets::default());
    assert!(!statuses[0].masked.contains("sk-aaaaaaaa"));
}
