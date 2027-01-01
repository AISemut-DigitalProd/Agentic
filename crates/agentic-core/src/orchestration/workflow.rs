use std::collections::HashMap;
use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;
use std::time::Instant;

use serde::{Deserialize, Serialize};
use tokio::sync::Semaphore;
use tokio::task::JoinSet;

pub const DEFAULT_WORKFLOW_CONCURRENCY: usize = 3;
pub const MAX_WORKFLOW_CONCURRENCY: usize = 4;

fn default_role() -> String { "worker".to_string() }
fn default_mode() -> String { "parallel".to_string() }
fn default_concurrency() -> usize { DEFAULT_WORKFLOW_CONCURRENCY }

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkflowTask {
    pub id: String,
    #[serde(default = "default_role")]
    pub role: String,
    pub prompt: String,
    #[serde(default)]
    pub model: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkflowPhase {
    pub name: String,
    #[serde(default = "default_mode")]
    pub mode: String,
    pub tasks: Vec<WorkflowTask>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkflowSpec {
    pub name: String,
    pub phases: Vec<WorkflowPhase>,
    #[serde(default)]
    pub aggregate_prompt: String,
    #[serde(default = "default_concurrency")]
    pub max_concurrency: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkflowStepResult {
    pub id: String,
    pub role: String,
    pub model: String,
    pub ok: bool,
    pub output: String,
    pub duration_ms: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkflowPhaseResult {
    pub name: String,
    pub mode: String,
    pub steps: Vec<WorkflowStepResult>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkflowRunReport {
    pub id: String,
    pub name: String,
    pub ok: bool,
    pub phases: Vec<WorkflowPhaseResult>,
    pub final_output: String,
    pub duration_ms: u64,
}

pub type ExecFuture = Pin<Box<dyn Future<Output = Result<(String, String), String>> + Send>>;

pub trait WorkflowExecutor: Send + Sync {
    fn run_task(&self, role: String, prompt: String, preferred_model: String) -> ExecFuture;
}

pub fn render_template(template: &str, vars: &HashMap<String, String>) -> String {
    let mut out = template.to_string();
    for (key, val) in vars {
        let token = format!("{{{{{key}}}}}");
        if out.contains(&token) {
            out = out.replace(&token, val);
        }
    }
    out
}

pub async fn execute_workflow(
    run_id: String,
    spec: WorkflowSpec,
    executor: Arc<dyn WorkflowExecutor>,
) -> WorkflowRunReport {
    let started = Instant::now();
    let gate = Arc::new(Semaphore::new(spec.max_concurrency.clamp(1, MAX_WORKFLOW_CONCURRENCY)));
    let mut vars: HashMap<String, String> = HashMap::new();
    let mut phase_results = Vec::new();
    let mut all_ok = true;
    let mut last_summary = String::new();

    for phase in &spec.phases {
        let mode = if phase.mode.eq_ignore_ascii_case("sequence") { "sequence" } else { "parallel" };
        let steps = if mode == "parallel" {
            run_parallel_phase(&phase.tasks, &vars, &executor, &gate).await
        } else {
            run_sequence_phase(&phase.tasks, &mut vars, &executor).await
        };
        let mut combined = Vec::new();
        for s in &steps {
            if !s.ok { all_ok = false; }
            vars.insert(s.id.clone(), s.output.clone());
            combined.push(format!("[{} / {}]\n{}", s.id, s.role, s.output));
        }
        last_summary = combined.join("\n\n");
        vars.insert("prev".into(), last_summary.clone());
        vars.insert(phase.name.clone(), last_summary.clone());
        phase_results.push(WorkflowPhaseResult { name: phase.name.clone(), mode: mode.into(), steps });
    }

    let final_output = if !spec.aggregate_prompt.trim().is_empty() {
        let rendered = render_template(&spec.aggregate_prompt, &vars);
        let full_prompt = format!("{rendered}\n\nPhase outputs:\n{last_summary}");
        match executor.run_task("aggregator".into(), full_prompt, String::new()).await {
            Ok((text, _)) => text,
            Err(err) => { all_ok = false; format!("Aggregator failed: {err}\n\n{last_summary}") }
        }
    } else {
        last_summary
    };

    WorkflowRunReport {
        id: run_id,
        name: spec.name,
        ok: all_ok,
        phases: phase_results,
        final_output,
        duration_ms: started.elapsed().as_millis() as u64,
    }
}

async fn run_parallel_phase(
    tasks: &[WorkflowTask],
    vars: &HashMap<String, String>,
    executor: &Arc<dyn WorkflowExecutor>,
    gate: &Arc<Semaphore>,
) -> Vec<WorkflowStepResult> {
    let mut set = JoinSet::new();
    for (idx, task) in tasks.iter().enumerate() {
        let prompt = render_template(&task.prompt, vars);
        let (role, id, model) = (task.role.clone(), task.id.clone(), task.model.clone());
        let (exec, sem) = (Arc::clone(executor), Arc::clone(gate));
        set.spawn(async move {
            let t0 = Instant::now();
            let _permit = sem.acquire_owned().await.ok();
            let (ok, output, used) = match exec.run_task(role.clone(), prompt, model.clone()).await {
                Ok((out, m)) => (true, out, m),
                Err(err) => (false, err, model),
            };
            (idx, WorkflowStepResult { id, role, model: used, ok, output, duration_ms: t0.elapsed().as_millis() as u64 })
        });
    }
    let mut indexed = Vec::new();
    while let Some(Ok(item)) = set.join_next().await { indexed.push(item); }
    indexed.sort_by_key(|(idx, _)| *idx);
    indexed.into_iter().map(|(_, s)| s).collect()
}

async fn run_sequence_phase(
    tasks: &[WorkflowTask],
    vars: &mut HashMap<String, String>,
    executor: &Arc<dyn WorkflowExecutor>,
) -> Vec<WorkflowStepResult> {
    let mut steps = Vec::new();
    for task in tasks {
        let t0 = Instant::now();
        let prompt = render_template(&task.prompt, vars);
        let (ok, output, used) = match executor.run_task(task.role.clone(), prompt, task.model.clone()).await {
            Ok((out, m)) => (true, out, m),
            Err(err) => (false, err, task.model.clone()),
        };
        vars.insert(task.id.clone(), output.clone());
        vars.insert("prev".into(), output.clone());
        steps.push(WorkflowStepResult {
            id: task.id.clone(), role: task.role.clone(), model: used, ok, output,
            duration_ms: t0.elapsed().as_millis() as u64,
        });
    }
    steps
}
