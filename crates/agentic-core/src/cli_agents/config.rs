use serde::{Deserialize, Serialize};

use super::meta::CLI_AGENTS;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CliAgentConfig {
    pub id: String,
    #[serde(default)]
    pub enabled: bool,
    #[serde(default)]
    pub command: String,
    #[serde(default)]
    pub extra_args: String,
}

impl CliAgentConfig {
    pub fn default_for(id: &str) -> Self {
        Self {
            id: id.to_string(),
            enabled: false,
            command: String::new(),
            extra_args: String::new(),
        }
    }
}

pub fn default_configs() -> Vec<CliAgentConfig> {
    CLI_AGENTS
        .iter()
        .map(|agent| CliAgentConfig::default_for(agent.id))
        .collect()
}
