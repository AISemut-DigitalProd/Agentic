use std::collections::HashSet;
use std::sync::Mutex;

use super::marker::EmergencyStop;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GateVerdict {
    Run,
    Paused { first_report: bool },
}

#[derive(Debug)]
pub struct PauseGate {
    stop: EmergencyStop,
    reported: Mutex<HashSet<String>>,
}

impl PauseGate {
    pub fn new(stop: EmergencyStop) -> Self {
        Self {
            stop,
            reported: Mutex::new(HashSet::new()),
        }
    }

    pub fn stop(&self) -> &EmergencyStop {
        &self.stop
    }

    pub fn check(&self, component: &str) -> GateVerdict {
        let mut reported = self.reported.lock().unwrap_or_else(|e| e.into_inner());
        if !self.stop.is_engaged() {
            reported.clear();
            return GateVerdict::Run;
        }
        GateVerdict::Paused {
            first_report: reported.insert(component.to_string()),
        }
    }
}
