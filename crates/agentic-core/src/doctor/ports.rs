use super::check::FixKind;
use crate::llm::KeyStatus;

pub trait CommandProbe {
    fn locate(&self, program: &str) -> Option<String>;
    fn version(&self, program: &str) -> Option<String>;
}

pub trait KeyTester {
    fn statuses(&self) -> Vec<KeyStatus>;
    fn test(&self, reference: &str) -> Result<(), String>;
}

pub trait BrowserProbe {
    fn is_connected(&self) -> bool;
}

pub trait FixRunner {
    fn run(&self, fix: FixKind) -> Result<String, String>;
}
