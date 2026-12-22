use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

use serde_json::{Value, json};
use tokio::runtime::Handle;

use super::brief::{DelegateBrief, worker_messages, worker_report};
use super::contract::run_contracted;
use super::runner::MAX_ACTIVE_WORKERS;
use super::worker::WorkerPort;
use crate::llm::ModelSpec;

pub const HANDLE_PREFIX: &str = "bg-";
pub const BACKGROUND_LIMIT_ERROR: &str = "Too many background delegates are running.";
const CONTRACT_FAILED: &str = "Output contract was not satisfied";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BackgroundResult {
    pub handle: String,
    pub report: String,
}

impl BackgroundResult {
    pub fn turn_message(&self) -> Value {
        json!({
            "role": "user",
            "content": format!("[Background delegate {} finished]\n{}", self.handle, self.report),
        })
    }
}

#[derive(Default)]
struct State {
    next: usize,
    running: usize,
    finished: VecDeque<BackgroundResult>,
}

#[derive(Clone)]
pub struct BackgroundDelegates {
    port: Arc<dyn WorkerPort>,
    runtime: Handle,
    state: Arc<Mutex<State>>,
}

impl BackgroundDelegates {
    pub fn new(port: Arc<dyn WorkerPort>, runtime: Handle) -> Self {
        Self {
            port,
            runtime,
            state: Arc::default(),
        }
    }

    pub fn running(&self) -> usize {
        self.state.lock().unwrap().running
    }

    pub fn start(
        &self,
        brief: DelegateBrief,
        models: Vec<ModelSpec>,
        schema: Option<Value>,
    ) -> Result<String, String> {
        let handle = self.reserve()?;
        let this = self.clone();
        let id = handle.clone();
        self.runtime.spawn(async move {
            let report = this.execute(brief, models, schema).await;
            this.finish(BackgroundResult { handle: id, report });
        });
        Ok(handle)
    }

    pub fn take_for_new_turn(&self, turn_active: bool) -> Vec<BackgroundResult> {
        if turn_active {
            return Vec::new();
        }
        self.state.lock().unwrap().finished.drain(..).collect()
    }

    fn reserve(&self) -> Result<String, String> {
        let mut state = self.state.lock().unwrap();
        if state.running >= MAX_ACTIVE_WORKERS {
            return Err(BACKGROUND_LIMIT_ERROR.to_string());
        }
        state.running += 1;
        state.next += 1;
        Ok(format!("{HANDLE_PREFIX}{}", state.next))
    }

    fn finish(&self, result: BackgroundResult) {
        let mut state = self.state.lock().unwrap();
        state.running -= 1;
        state.finished.push_back(result);
    }

    async fn execute(
        &self,
        brief: DelegateBrief,
        models: Vec<ModelSpec>,
        schema: Option<Value>,
    ) -> String {
        let extracted = match brief.url.is_empty() {
            true => None,
            false => self.port.extract(&brief.url).await.ok(),
        };
        let messages = worker_messages(&brief, extracted.as_deref());
        let Some(schema) = schema else {
            let reply = self.port.run(models, messages).await;
            return worker_report(&brief.role, reply);
        };
        let outcome = run_contracted(self.port.as_ref(), models, messages, &schema).await;
        let reply = match outcome {
            Ok(value) => Ok((value.to_string(), String::new())),
            Err(errors) => Err(format!("{CONTRACT_FAILED}: {}", errors.join("; "))),
        };
        worker_report(&brief.role, reply)
    }
}
