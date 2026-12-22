use agentic_core::cli_agents::{CliAgentConfig, meta, to_model_spec};
use agentic_core::llm::ModelSpec;
use agentic_core::settings::AgentSettings;

fn enabled_cli_models(configs: &[CliAgentConfig]) -> Vec<ModelSpec> {
    configs
        .iter()
        .filter(|config| config.enabled)
        .filter_map(|config| meta(&config.id))
        .map(to_model_spec)
        .collect()
}

pub(super) fn selectable_models(settings: &AgentSettings) -> Vec<ModelSpec> {
    let mut models = settings.models.clone();
    models.extend(enabled_cli_models(&settings.agent_cli_agents));
    models
}
