#![allow(dead_code)]

use std::sync::{Arc, Mutex};

use agentic_core::agent::AgentUi;

#[derive(Clone, Default)]
pub struct RecordingUi {
    pub logs: Arc<Mutex<Vec<String>>>,
}

impl RecordingUi {
    pub fn lines(&self) -> Vec<String> {
        self.logs.lock().unwrap().clone()
    }
}

impl AgentUi for RecordingUi {
    fn log(&self, line: &str) {
        self.logs.lock().unwrap().push(line.to_string());
    }

    fn status(&self, _text: &str) {}
}
