use agentic_core::agent::{ActionExecutor, ActionOutcome, AgentUi};
use serde_json::Value;

const NO_BROWSER_OBSERVATION: &str = "<no browser or desktop available in headless mode>";

pub struct StderrUi;

impl AgentUi for StderrUi {
    fn log(&self, line: &str) {
        eprintln!("{line}");
    }

    fn status(&self, text: &str) {
        eprintln!("[{text}]");
    }
}

pub struct HeadlessExecutor;

impl ActionExecutor for HeadlessExecutor {
    fn execute(&mut self, _action: &Value) -> ActionOutcome {
        ActionOutcome::Continue {
            observation: NO_BROWSER_OBSERVATION.to_string(),
        }
    }
}
