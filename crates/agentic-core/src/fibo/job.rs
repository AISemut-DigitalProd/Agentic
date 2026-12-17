use std::sync::mpsc::Sender;

use tokio::runtime::Handle;

use super::provider::FiboAccess;
use super::request::FiboRequest;
use super::run::{FiboResult, run_fibo};
use crate::agent::CompletionEvent;

#[derive(Debug, Clone, PartialEq)]
pub struct FiboOutcome {
    pub title: String,
    pub slug: String,
    pub result: Result<FiboResult, String>,
}

#[derive(Clone)]
pub struct FiboRunner {
    pub http: reqwest::Client,
    pub access: Option<FiboAccess>,
    pub handle: Handle,
    pub completions: Sender<CompletionEvent>,
}

impl FiboRunner {
    pub fn spawn(&self, title: String, slug: String, request: FiboRequest, timeout_secs: u64) {
        let http = self.http.clone();
        let access = self.access.clone();
        let completions = self.completions.clone();
        self.handle.spawn(async move {
            let result = run_fibo(&http, access.as_ref(), &request, timeout_secs).await;
            let outcome = FiboOutcome {
                title,
                slug,
                result,
            };
            let _ = completions.send(CompletionEvent::Fibo(outcome));
        });
    }
}
