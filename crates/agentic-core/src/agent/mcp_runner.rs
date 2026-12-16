use std::future::Future;
use std::sync::Arc;
use std::sync::mpsc::Sender;
use std::time::Instant;

use tokio::runtime::Handle;

use super::completion::{ActionOutcome, CompletionEvent};
use super::observation_event::{Failure, Observation};
use crate::mcp::{McpHub, OAUTH_REQUIRED_PREFIX};

#[derive(Debug, Clone, PartialEq)]
pub enum McpOutcome {
    Done {
        log: String,
        observation: Observation,
    },
    OAuth {
        server: String,
        auth_url: Result<String, String>,
    },
}

#[derive(Clone)]
pub struct McpRunner {
    pub hub: Arc<McpHub>,
    pub handle: Handle,
    pub completions: Sender<CompletionEvent>,
}

pub(super) struct McpJob {
    pub server: String,
    pub failure_key: Option<String>,
    pub fail_log: String,
    pub fail_text: String,
}

pub(super) struct McpReport {
    pub log: String,
    pub text: String,
}

impl McpRunner {
    pub(super) fn spawn<W, F>(&self, job: McpJob, work: W) -> ActionOutcome
    where
        W: FnOnce(Arc<McpHub>) -> F + Send + 'static,
        F: Future<Output = Result<McpReport, String>> + Send + 'static,
    {
        let hub = self.hub.clone();
        let completions = self.completions.clone();
        self.handle.spawn(async move {
            let outcome = match work(hub.clone()).await {
                Ok(report) => done(report.log, Observation::new(report.text, Instant::now())),
                Err(error) if error.starts_with(OAUTH_REQUIRED_PREFIX) => {
                    oauth(&hub, &job.server, &error).await
                }
                Err(error) => failed(job, error),
            };
            let _ = completions.send(CompletionEvent::Mcp(outcome));
        });
        ActionOutcome::Async
    }
}

fn done(log: String, observation: Observation) -> McpOutcome {
    McpOutcome::Done { log, observation }
}

fn failed(job: McpJob, error: String) -> McpOutcome {
    let observation = Observation::new(format!("{}{error}", job.fail_text), Instant::now());
    let failure = job.failure_key.map(|key| Failure {
        key,
        detail: error.clone(),
    });
    done(
        format!("{}{error}", job.fail_log),
        observation.failed(failure),
    )
}

async fn oauth(hub: &McpHub, fallback: &str, error: &str) -> McpOutcome {
    let named = error.trim_start_matches(OAUTH_REQUIRED_PREFIX);
    let server = if named.is_empty() { fallback } else { named }.to_string();
    let auth_url = hub.start_oauth(&server).await.map(|flow| flow.auth_url);
    McpOutcome::OAuth { server, auth_url }
}
