use serde::{Deserialize, Serialize};

use super::agent_settings::AgentSettings;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct SafetyToggles {
    pub smart_approval: bool,
    pub mcp_osv_check: bool,
    pub memory_write_approval: bool,
    pub skill_write_approval: bool,
}

impl Default for SafetyToggles {
    fn default() -> Self {
        Self::from_settings(&AgentSettings::default())
    }
}

impl SafetyToggles {
    pub fn from_settings(settings: &AgentSettings) -> Self {
        Self {
            smart_approval: settings.agent_smart_approval,
            mcp_osv_check: settings.agent_mcp_osv_check,
            memory_write_approval: settings.agent_memory_write_approval,
            skill_write_approval: settings.agent_skill_write_approval,
        }
    }

    pub fn apply(&self, settings: &mut AgentSettings) {
        settings.agent_smart_approval = self.smart_approval;
        settings.agent_mcp_osv_check = self.mcp_osv_check;
        settings.agent_memory_write_approval = self.memory_write_approval;
        settings.agent_skill_write_approval = self.skill_write_approval;
    }
}
