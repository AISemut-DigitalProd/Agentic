use serde::{Deserialize, Serialize};

use super::locale_setting::DEFAULT_LOCALE_CODE;
use super::orchestration::SINGLE_MODE;
use crate::agent::{DEFAULT_MAX_RUN_TOKENS, DEFAULT_MAX_STEPS};
use crate::cli_agents::CliAgentConfig;
use crate::llm::{KeyPoolConfig, MixtureConfig, ModelSpec};
use crate::memory::RETENTION_DISABLED;

pub use crate::ui_text::DEFAULT_MODEL_LABEL;
pub const DEFAULT_BASE_URL: &str = "";
pub const DEFAULT_SWITCH_MODE: &str = "priority_round_robin";
pub const DEFAULT_POINTER_MODE: &str = "on_action";
pub const DEFAULT_PANEL_MODE: &str = "side";
pub const DEFAULT_THEME: &str = "system";
pub const DEFAULT_VPN_MODE: &str = "off";
pub const DEFAULT_VPN_DOH: &str = "cloudflare";
pub const DEFAULT_VPN_SCHEME: &str = "socks5";
pub const DEFAULT_VPN_BYPASS: &str = "localhost, 127.0.0.1, ::1, *.local";
pub const DEFAULT_BROWSER_BACKEND: &str = "integrated";
pub const DEFAULT_CHROME_CDP_URL: &str = "http://127.0.0.1:9222";
pub const DEFAULT_EDITOR_COMMAND: &str = "code";
pub const DEFAULT_OBSIDIAN_VAULT: &str = "";
pub const DEFAULT_MAX_CYCLES: u32 = 5;
pub const DEFAULT_PYTHON_MODE: &str = "auto";

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AgentSettings {
    pub models: Vec<ModelSpec>,
    pub agent_priority: Vec<String>,
    pub ai_switch_mode: String,
    pub auxiliary_model: String,
    pub agent_max_steps: u32,
    pub agent_max_run_tokens: u64,
    pub agent_auto_allow: bool,
    pub agent_auto_continue: bool,
    pub agent_max_cycles: u32,
    pub agent_context_compress: bool,
    pub agent_pointer_mode: String,
    pub agent_reasoning_effort: String,
    pub agent_panel_mode: String,
    pub embed_base: String,
    pub embed_model: String,
    pub python_mode: String,
    pub agent_orchestration_mode: String,
    pub agent_orchestrator_model: String,
    pub memory_retention_days: u32,
    pub agent_mixture: MixtureConfig,
    pub agent_voice_narration: bool,
    pub whisper_model: String,
    pub agent_cli_agents: Vec<CliAgentConfig>,
    pub agent_memory_write_approval: bool,
    pub agent_skill_write_approval: bool,
    pub agent_smart_approval: bool,
    pub agent_mcp_osv_check: bool,
    pub gateway_enabled: bool,
    pub gateway_allowed_chats: Vec<i64>,
    pub agent_saving_mode: bool,
    pub agent_saving_local_model: String,
    pub agent_saving_cheap_model: String,
    pub agent_key_pool: KeyPoolConfig,
    pub agent_locale: String,
    pub agent_theme: String,
    pub vpn_mode: String,
    pub vpn_doh_provider: String,
    pub vpn_proxy_scheme: String,
    pub vpn_proxy_host: String,
    pub vpn_proxy_port: u16,
    pub vpn_bypass_domains: String,
    pub privacy_ad_shield: bool,
    pub browser_backend: String,
    pub chrome_cdp_url: String,
    pub editor_command: String,
    pub obsidian_vault_path: String,
    pub obsidian_auto_sync: bool,
    pub ide_workspace_dir: String,
}

impl Default for AgentSettings {
    fn default() -> Self {
        Self {
            models: vec![default_model()],
            agent_priority: Vec::new(),
            ai_switch_mode: DEFAULT_SWITCH_MODE.into(),
            auxiliary_model: String::new(),
            agent_max_steps: DEFAULT_MAX_STEPS,
            agent_max_run_tokens: DEFAULT_MAX_RUN_TOKENS,
            agent_auto_allow: false,
            agent_auto_continue: true,
            agent_max_cycles: DEFAULT_MAX_CYCLES,
            agent_context_compress: true,
            agent_pointer_mode: DEFAULT_POINTER_MODE.into(),
            agent_reasoning_effort: String::new(),
            agent_panel_mode: DEFAULT_PANEL_MODE.into(),
            embed_base: String::new(),
            embed_model: String::new(),
            python_mode: DEFAULT_PYTHON_MODE.into(),
            agent_orchestration_mode: SINGLE_MODE.into(),
            agent_orchestrator_model: String::new(),
            memory_retention_days: RETENTION_DISABLED,
            agent_mixture: MixtureConfig::default(),
            agent_voice_narration: false,
            whisper_model: String::new(),
            agent_cli_agents: Vec::new(),
            agent_memory_write_approval: false,
            agent_skill_write_approval: false,
            agent_smart_approval: false,
            agent_mcp_osv_check: true,
            gateway_enabled: false,
            gateway_allowed_chats: Vec::new(),
            agent_saving_mode: false,
            agent_saving_local_model: String::new(),
            agent_saving_cheap_model: String::new(),
            agent_key_pool: KeyPoolConfig::default(),
            agent_locale: DEFAULT_LOCALE_CODE.into(),
            agent_theme: DEFAULT_THEME.into(),
            vpn_mode: DEFAULT_VPN_MODE.into(),
            vpn_doh_provider: DEFAULT_VPN_DOH.into(),
            vpn_proxy_scheme: DEFAULT_VPN_SCHEME.into(),
            vpn_proxy_host: String::new(),
            vpn_proxy_port: 1080,
            vpn_bypass_domains: DEFAULT_VPN_BYPASS.into(),
            privacy_ad_shield: true,
            browser_backend: DEFAULT_BROWSER_BACKEND.into(),
            chrome_cdp_url: DEFAULT_CHROME_CDP_URL.into(),
            editor_command: DEFAULT_EDITOR_COMMAND.into(),
            obsidian_vault_path: DEFAULT_OBSIDIAN_VAULT.into(),
            obsidian_auto_sync: true,
            ide_workspace_dir: String::new(),
        }
    }
}

fn default_model() -> ModelSpec {
    ModelSpec {
        label: DEFAULT_MODEL_LABEL.into(),
        base_url: DEFAULT_BASE_URL.into(),
        ..ModelSpec::default()
    }
}
