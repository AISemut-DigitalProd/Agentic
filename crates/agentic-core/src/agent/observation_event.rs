use std::time::Instant;

use serde_json::Value;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Failure {
    pub key: String,
    pub detail: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Observation {
    pub text: String,
    pub attachments: Vec<Value>,
    pub not_before: Instant,
    pub failure: Option<Failure>,
    pub verified: bool,
}

impl Observation {
    pub fn new(text: impl Into<String>, not_before: Instant) -> Self {
        Self {
            text: text.into(),
            attachments: Vec::new(),
            not_before,
            failure: None,
            verified: false,
        }
    }

    pub fn with_attachment(mut self, attachment: Value) -> Self {
        self.attachments.push(attachment);
        self
    }

    pub fn failed(mut self, failure: Option<Failure>) -> Self {
        self.failure = failure;
        self
    }

    pub fn verified(mut self, verified: bool) -> Self {
        self.verified = verified;
        self
    }
}
