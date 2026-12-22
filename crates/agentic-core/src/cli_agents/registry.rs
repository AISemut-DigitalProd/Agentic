use std::sync::RwLock;

use super::config::CliAgentConfig;

static CONFIGS: RwLock<Vec<CliAgentConfig>> = RwLock::new(Vec::new());

pub fn set_cli_configs(configs: Vec<CliAgentConfig>) {
    if let Ok(mut guard) = CONFIGS.write() {
        *guard = configs;
    }
}

pub fn cli_config(id: &str) -> CliAgentConfig {
    let wanted = id.trim().to_lowercase();
    CONFIGS
        .read()
        .ok()
        .and_then(|guard| guard.iter().find(|config| config.id == wanted).cloned())
        .unwrap_or_else(|| CliAgentConfig::default_for(&wanted))
}
