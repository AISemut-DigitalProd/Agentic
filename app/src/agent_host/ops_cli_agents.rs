use agentic_core::cli_agents::{
    CLI_AGENTS, CliAgentConfig, cli_config, detect_binary, set_cli_configs,
};
use agentic_core::settings::{load_settings, save_settings};
use serde_json::{Value, json};
use tauri::{AppHandle, Manager};

use super::panel_ui::emit;
use super::setup::spawn_setup;
use crate::state::AppState;

const RENDER_EVENT: &str = "cliAgentsRender";
const STATUS_EVENT: &str = "cliAgentsStatus";
const CONFIGS_FIELD: &str = "configs";
const AGENT_FIELD: &str = "agent";
const INVALID_CONFIGS_MESSAGE: &str = "Could not read CLI agent config.";
const SAVE_FAILED_PREFIX: &str = "Failed to save: ";
const SAVED_MESSAGE: &str = "Saved.";
const FOUND_PREFIX: &str = "Found: ";
const NOT_FOUND_MESSAGE: &str = "Not found on this computer.";
const UNKNOWN_AGENT_MESSAGE: &str = "Unknown CLI agent.";

pub fn handle(app: &AppHandle, op: &str, payload: &Value) -> bool {
    match op {
        "cliAgentsPage" => render(app),
        "cliAgentsSave" => save(app, payload),
        "cliAgentsTest" => test(app, payload),
        _ => return false,
    }
    true
}

fn merged_configs(stored: &[CliAgentConfig]) -> Vec<CliAgentConfig> {
    CLI_AGENTS
        .iter()
        .map(|agent| {
            stored
                .iter()
                .find(|config| config.id == agent.id)
                .cloned()
                .unwrap_or_else(|| CliAgentConfig::default_for(agent.id))
        })
        .collect()
}

fn render(app: &AppHandle) {
    let settings = load_settings(&app.state::<AppState>().paths);
    let agents: Vec<Value> = merged_configs(&settings.agent_cli_agents)
        .iter()
        .zip(CLI_AGENTS.iter())
        .map(|(config, meta)| {
            json!({
                "id": meta.id,
                "label": meta.label,
                "hint": meta.hint,
                "modelLabel": meta.model_label,
                "color": format!("#{:06x}", meta.color_hex),
                "enabled": config.enabled,
                "command": config.command,
                "defaultCommand": meta.default_bin,
                "extraArgs": config.extra_args,
                "detected": detect_binary(meta.id, &config.command).is_some(),
            })
        })
        .collect();
    emit(app, RENDER_EVENT, json!({ "agents": agents }));
}

fn emit_status(app: &AppHandle, ok: bool, text: &str) {
    emit(app, STATUS_EVENT, json!({ "ok": ok, "text": text }));
}

fn save(app: &AppHandle, payload: &Value) {
    let Ok(configs) = serde_json::from_value::<Vec<CliAgentConfig>>(payload[CONFIGS_FIELD].clone())
    else {
        return emit_status(app, false, INVALID_CONFIGS_MESSAGE);
    };
    let paths = &app.state::<AppState>().paths;
    let mut settings = load_settings(paths);
    settings.agent_cli_agents = merged_configs(&configs);
    if let Err(error) = save_settings(paths, &settings) {
        return emit_status(app, false, &format!("{SAVE_FAILED_PREFIX}{error}"));
    }
    set_cli_configs(settings.agent_cli_agents);
    spawn_setup(app.clone());
    emit_status(app, true, SAVED_MESSAGE);
}

fn test(app: &AppHandle, payload: &Value) {
    let id = payload[AGENT_FIELD].as_str().unwrap_or_default();
    if !CLI_AGENTS.iter().any(|agent| agent.id == id) {
        return emit_status(app, false, UNKNOWN_AGENT_MESSAGE);
    }
    let custom_command = payload["command"]
        .as_str()
        .map(str::to_string)
        .unwrap_or_else(|| cli_config(id).command);
    match detect_binary(id, &custom_command) {
        Some(path) => emit_status(app, true, &format!("{FOUND_PREFIX}{}", path.display())),
        None => emit_status(app, false, NOT_FOUND_MESSAGE),
    }
}
