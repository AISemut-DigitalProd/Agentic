#![allow(dead_code)]

use agentic_core::agent::AgentUi;

pub struct NullUi;

impl AgentUi for NullUi {
    fn log(&self, _line: &str) {}
    fn status(&self, _text: &str) {}
}
