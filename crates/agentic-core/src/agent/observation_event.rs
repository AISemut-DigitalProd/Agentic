use std::time::Instant;

use serde_json::Value;

#[derive(Debug, Clone, PartialEq)]
pub struct Observation {
    pub text: String,
    pub attachments: Vec<Value>,
    pub not_before: Instant,
    pub failed: bool,
    pub verified: bool,
}

impl Observation {
    pub fn new(text: impl Into<String>, not_before: Instant) -> Self {
        Self {
            text: text.into(),
            attachments: Vec::new(),
            not_before,
            failed: false,
            verified: false,
        }
    }

    pub fn with_attachment(mut self, attachment: Value) -> Self {
        self.attachments.push(attachment);
        self
    }

    pub fn failed(mut self, failed: bool) -> Self {
        self.failed = failed;
        self
    }

    pub fn verified(mut self, verified: bool) -> Self {
        self.verified = verified;
        self
    }
}
