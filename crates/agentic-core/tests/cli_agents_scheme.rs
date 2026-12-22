use agentic_core::cli_agents::{
    CLI_AGENTS, CliAgentConfig, cli_base_url, cli_id_from_base_url, default_configs,
    is_cli_base_url, meta, to_model_spec,
};

#[test]
fn builds_scheme_url() {
    assert_eq!(cli_base_url(" Claude "), "cli://claude");
}

#[test]
fn recognises_scheme_case_insensitively() {
    assert!(is_cli_base_url("CLI://codex"));
    assert!(!is_cli_base_url("https://example.com"));
    assert!(!is_cli_base_url(""));
}

#[test]
fn extracts_agent_id() {
    assert_eq!(cli_id_from_base_url("cli://kilo/"), Some("kilo"));
    assert_eq!(cli_id_from_base_url("cli://"), None);
    assert_eq!(cli_id_from_base_url("http://kilo"), None);
}

#[test]
fn model_spec_routes_through_scheme() {
    let spec = to_model_spec(meta("hermes").unwrap());
    assert_eq!(spec.base_url, "cli://hermes");
    assert_eq!(spec.model, "hermes");
    assert!(spec.api_key.is_empty());
}

#[test]
fn unknown_agent_has_no_meta() {
    assert!(meta("nope").is_none());
    assert!(meta(" CODEX ").is_some());
}

#[test]
fn default_configs_cover_every_agent_disabled() {
    let configs = default_configs();
    assert_eq!(configs.len(), CLI_AGENTS.len());
    assert!(configs.iter().all(|config| !config.enabled));
}

#[test]
fn config_deserializes_with_defaults() {
    let config: CliAgentConfig = serde_json::from_str(r#"{"id":"codex"}"#).unwrap();
    assert_eq!(config, CliAgentConfig::default_for("codex"));
}
