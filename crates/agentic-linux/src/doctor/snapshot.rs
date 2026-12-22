use agentic_core::doctor::{BrowserProbe, KeyTester};
use agentic_core::llm::{KeyState, KeyStatus};

pub struct SnapshotKeyTester {
    statuses: Vec<KeyStatus>,
}

impl SnapshotKeyTester {
    pub fn new(statuses: Vec<KeyStatus>) -> Self {
        Self { statuses }
    }
}

impl KeyTester for SnapshotKeyTester {
    fn statuses(&self) -> Vec<KeyStatus> {
        self.statuses.clone()
    }

    fn test(&self, reference: &str) -> Result<(), String> {
        let status = self
            .statuses
            .iter()
            .find(|status| status.reference == reference)
            .ok_or_else(|| format!("unknown key {reference}"))?;
        match status.state {
            KeyState::Ready | KeyState::CoolingDown => Ok(()),
            KeyState::Exhausted => Err("key quota is exhausted".to_string()),
            KeyState::Rejected => Err("key was rejected by the provider".to_string()),
        }
    }
}

pub struct StaticBrowserProbe {
    connected: bool,
}

impl StaticBrowserProbe {
    pub fn new(connected: bool) -> Self {
        Self { connected }
    }
}

impl BrowserProbe for StaticBrowserProbe {
    fn is_connected(&self) -> bool {
        self.connected
    }
}
