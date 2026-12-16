use agentic_core::agent::{ActionExecutor, ActionOutcome};
use serde_json::Value;
use tauri::AppHandle;

pub struct PageExecutor {
    app: AppHandle,
}

impl PageExecutor {
    pub fn new(app: AppHandle) -> Self {
        Self { app }
    }

    pub fn app(&self) -> &AppHandle {
        &self.app
    }
}

impl ActionExecutor for PageExecutor {
    fn execute(&mut self, action: &Value) -> ActionOutcome {
        let name = action["action"].as_str().unwrap_or_default();
        ActionOutcome::Continue {
            observation: format!("Unsupported action: {name}"),
        }
    }
}
