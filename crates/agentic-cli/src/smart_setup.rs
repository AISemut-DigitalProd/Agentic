use std::sync::Arc;

use agentic_core::agent::SmartApproval;
use agentic_core::approval::ModelJudge;
use agentic_core::llm::{ChatRequest, LlmClient};
use agentic_core::settings::AgentSettings;
use tokio::runtime::Handle;

pub fn smart_approval(
    settings: &AgentSettings,
    client: &Arc<LlmClient>,
    template: &ChatRequest,
    handle: Handle,
) -> Option<SmartApproval> {
    if !settings.agent_smart_approval {
        return None;
    }
    Some(SmartApproval {
        judge: Arc::new(ModelJudge::new(client.clone(), handle, template.clone())),
        operator_policy: String::new(),
    })
}
