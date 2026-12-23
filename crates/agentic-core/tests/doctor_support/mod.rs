#![allow(dead_code)]

use std::cell::RefCell;
use std::collections::HashMap;

use agentic_core::doctor::{BrowserProbe, CommandProbe, FixKind, FixRunner, KeyTester};
use agentic_core::llm::{KeyState, KeyStatus};

pub struct FakeCommands(pub HashMap<&'static str, &'static str>);

impl CommandProbe for FakeCommands {
    fn locate(&self, program: &str) -> Option<String> {
        self.0.get(program).map(|path| path.to_string())
    }

    fn version(&self, program: &str) -> Option<String> {
        self.0.get(program).map(|_| "1.0".to_string())
    }
}

pub struct FakeKeys {
    pub statuses: Vec<KeyStatus>,
    pub failing: Option<&'static str>,
}

impl KeyTester for FakeKeys {
    fn statuses(&self) -> Vec<KeyStatus> {
        self.statuses.clone()
    }

    fn test(&self, reference: &str) -> Result<(), String> {
        match self.failing {
            Some(bad) if bad == reference => Err("401 unauthorized".into()),
            _ => Ok(()),
        }
    }
}

pub struct FakeBrowser(pub bool);

impl BrowserProbe for FakeBrowser {
    fn is_connected(&self) -> bool {
        self.0
    }
}

#[derive(Default)]
pub struct RecordingRunner(pub RefCell<Vec<FixKind>>);

impl FixRunner for RecordingRunner {
    fn run(&self, fix: FixKind) -> Result<String, String> {
        self.0.borrow_mut().push(fix);
        Ok("done".into())
    }
}

pub fn status(reference: &str, state: KeyState) -> KeyStatus {
    KeyStatus {
        reference: reference.into(),
        masked: format!("sk-...{reference}"),
        state,
        retry_in: None,
        quota: None,
        uses: 0,
    }
}

pub fn all_commands() -> FakeCommands {
    FakeCommands(HashMap::from([
        ("whisper-cli", "/usr/bin/whisper-cli"),
        ("tesseract", "/usr/bin/tesseract"),
        ("bwrap", "/usr/bin/bwrap"),
        ("ollama", "/usr/bin/ollama"),
    ]))
}
