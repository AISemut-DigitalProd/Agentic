use std::collections::{HashMap, VecDeque};
use std::sync::{Arc, Mutex};

use serde_json::{Value, json};
use tokio::runtime::Handle;
use tokio::task::AbortHandle;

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

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BackgroundStatus {
    Running,
    Finished(String),
    Unknown,
}

#[derive(Default)]
struct State {
    next: usize,
    running: HashMap<String, AbortHandle>,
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
        self.state.lock().unwrap().running.len()
    }

    pub fn start(
        &self,
        brief: DelegateBrief,
        models: Vec<ModelSpec>,
        schema: Option<Value>,
    ) -> Result<String, String> {
        let mut state = self.state.lock().unwrap();
        if state.running.len() >= MAX_ACTIVE_WORKERS {
            return Err(BACKGROUND_LIMIT_ERROR.to_string());
        }
        state.next += 1;
        let handle = format!("{HANDLE_PREFIX}{}", state.next);
        let this = self.clone();
        let id = handle.clone();
        let task = self.runtime.spawn(async move {
            let report = this.execute(brief, models, schema).await;
            this.finish(BackgroundResult { handle: id, report });
        });
        state.running.insert(handle.clone(), task.abort_handle());
        Ok(handle)
    }

    pub fn poll(&self, handle: &str) -> BackgroundStatus {
        let state = self.state.lock().unwrap();
        if state.running.contains_key(handle) {
            return BackgroundStatus::Running;
        }
        match state.finished.iter().find(|result| result.handle == handle) {
            Some(result) => BackgroundStatus::Finished(result.report.clone()),
            None => BackgroundStatus::Unknown,
        }
    }

    pub fn cancel(&self, handle: &str) -> bool {
        let Some(task) = self.state.lock().unwrap().running.remove(handle) else {
            return false;
        };
        task.abort();
        true
    }

    pub fn take_for_new_turn(&self, turn_active: bool) -> Vec<BackgroundResult> {
        if turn_active {
            return Vec::new();
        }
        self.state.lock().unwrap().finished.drain(..).collect()
    }

    fn finish(&self, result: BackgroundResult) {
        let mut state = self.state.lock().unwrap();
        if state.running.remove(&result.handle).is_some() {
            state.finished.push_back(result);
        }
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
