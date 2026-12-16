use std::sync::mpsc::{Receiver, channel};
use std::time::Duration;

use agentic_core::agent::{ActionExecutor, ActionOutcome, CompletionEvent, Observation};
use serde_json::Value;
use tauri::AppHandle;

use crate::agent_host::PageExecutor;

const POLL_INTERVAL: Duration = Duration::from_millis(50);
const POLL_ATTEMPTS: u32 = 400;
const SELF_TEST_POINTER_MODE: &str = "on_action";

pub struct ExecutorDriver {
    executor: PageExecutor,
    completions: Receiver<CompletionEvent>,
}

impl ExecutorDriver {
    pub fn new(app: &AppHandle) -> Self {
        Self::with_vision(app, false)
    }

    pub fn with_vision(app: &AppHandle, has_vision: bool) -> Self {
        let (sender, completions) = channel();
        let executor = PageExecutor::new(app.clone(), sender, SELF_TEST_POINTER_MODE.into())
            .with_vision(has_vision);
        Self {
            executor,
            completions,
        }
    }

    pub fn execute(&mut self, action: &Value) -> ActionOutcome {
        self.executor.execute(action)
    }

    pub async fn complete(&mut self, action: &Value) -> Result<Observation, String> {
        match self.execute(action) {
            ActionOutcome::Async => self.wait_for_completion().await,
            other => Err(format!("expected async outcome, got {other:?}")),
        }
    }

    pub async fn wait_for_completion(&mut self) -> Result<Observation, String> {
        for _ in 0..POLL_ATTEMPTS {
            if let Ok(CompletionEvent::Observation(observation)) = self.completions.try_recv() {
                return Ok(observation);
            }
            tokio::time::sleep(POLL_INTERVAL).await;
        }
        Err("completion never arrived".into())
    }
}
