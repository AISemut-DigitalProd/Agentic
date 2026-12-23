#![allow(dead_code)]

use agentic_core::agent::{BrowserPort, EvalFuture};
use serde_json::Value;

pub struct FakeBrowser {
    pub active: bool,
    pub result: Result<Value, String>,
}

impl BrowserPort for FakeBrowser {
    fn has_active_page(&self) -> bool {
        self.active
    }

    fn eval(&self, _js: &str) -> EvalFuture {
        let result = self.result.clone();
        Box::pin(async move { result })
    }
}
