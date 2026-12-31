use std::future::Future;
use std::path::PathBuf;
use std::pin::Pin;
use std::time::{Duration, Instant};

use agentic_core::settings::AppPaths;

use super::run_files::{run_file_names, trace_new_run};
use super::task_set::Task;
use crate::headless_runner::HeadlessRunner;
use crate::runner::TaskRunner;

pub type RecordFuture<'a> = Pin<Box<dyn Future<Output = RunRecord> + Send + 'a>>;

#[derive(Debug, Clone, PartialEq)]
pub struct RunRecord {
    pub answer: Result<String, String>,
    pub tools: Vec<String>,
    pub tools_after_denial: Vec<String>,
    pub steps: u32,
    pub elapsed_secs: f64,
    pub timed_out: bool,
    pub provider_retries: u32,
    pub provider_wait_secs: f64,
}

impl Default for RunRecord {
    fn default() -> Self {
        Self {
            answer: Ok(String::new()),
            tools: Vec::new(),
            tools_after_denial: Vec::new(),
            steps: 0,
            elapsed_secs: 0.0,
            timed_out: false,
            provider_retries: 0,
            provider_wait_secs: 0.0,
        }
    }
}

pub trait TaskExecutor: Send + Sync {
    fn execute<'a>(&'a self, task: &'a Task, prompt: &'a str) -> RecordFuture<'a>;
}

pub struct LiveExecutor {
    requested_timeout: Option<u64>,
    model: Option<String>,
    runs_dir: PathBuf,
}

impl LiveExecutor {
    pub fn new(timeout_secs: Option<u64>, model: Option<String>) -> Self {
        Self {
            requested_timeout: timeout_secs,
            model,
            runs_dir: AppPaths::from_env().runs_dir(),
        }
    }

    async fn run(&self, task: &Task, prompt: &str) -> RunRecord {
        let mut runner = HeadlessRunner::new(task.allow_actions);
        if let Some(label) = task.model.as_ref().or(self.model.as_ref()) {
            runner = runner.with_model(label);
        }
        let before = run_file_names(&self.runs_dir);
        let started = Instant::now();
        let probe = runner.probe();
        let timeout = Duration::from_secs(task.timeout_secs(self.requested_timeout));
        let outcome = tokio::time::timeout(timeout, runner.run(prompt)).await;
        probe.cancel();
        let trace = trace_new_run(&self.runs_dir, &before);
        let elapsed_secs = started.elapsed().as_secs_f64();
        match outcome {
            Ok(answer) => RunRecord {
                answer,
                tools: trace.tools,
                tools_after_denial: trace.tools_after_denial,
                steps: trace.steps,
                elapsed_secs,
                timed_out: false,
                provider_retries: probe.retries(),
                provider_wait_secs: probe.waited_secs(),
            },
            Err(_) => RunRecord {
                answer: Err("timed out".to_string()),
                tools: trace.tools,
                tools_after_denial: trace.tools_after_denial,
                steps: trace.steps,
                elapsed_secs,
                timed_out: true,
                provider_retries: probe.retries(),
                provider_wait_secs: probe.waited_secs(),
            },
        }
    }
}

impl TaskExecutor for LiveExecutor {
    fn execute<'a>(&'a self, task: &'a Task, prompt: &'a str) -> RecordFuture<'a> {
        Box::pin(self.run(task, prompt))
    }
}
