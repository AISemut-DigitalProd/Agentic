use std::sync::Arc;
use std::sync::mpsc::Sender;

use agentic_core::agent::CompletionEvent;
use agentic_core::delegate::{BackgroundDelegates, DelegateRunner, LlmWorkers};
use agentic_core::llm::{ChatRequest, LlmClient};
use agentic_core::settings::AgentSettings;

pub fn delegate_runner(
    settings: &AgentSettings,
    client: Arc<LlmClient>,
    template: &ChatRequest,
    completions: &Sender<CompletionEvent>,
) -> DelegateRunner {
    let resolved = AgentSettings {
        models: template.models.clone(),
        ..settings.clone()
    };
    DelegateRunner::new(
        Arc::new(LlmWorkers::new(client, template.clone())),
        resolved,
        tauri::async_runtime::handle().inner().clone(),
        completions.clone(),
    )
}

pub fn background_delegates(client: Arc<LlmClient>, template: &ChatRequest) -> BackgroundDelegates {
    BackgroundDelegates::new(
        Arc::new(LlmWorkers::new(client, template.clone())),
        tauri::async_runtime::handle().inner().clone(),
    )
}
