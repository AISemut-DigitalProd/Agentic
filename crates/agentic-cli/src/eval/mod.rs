pub mod check;
pub mod executor;
pub mod report;
pub mod request;
pub mod run_files;
pub mod task_set;
pub mod workspace;

use check::evaluate;
use executor::{LiveExecutor, RunRecord, TaskExecutor};
use report::{EvalReport, TaskResult, answer_preview, write_report};
use request::EvalRequest;
use task_set::{Task, load_tasks, select_tasks};
use workspace::TaskWorkspace;

const NO_TASKS: &str = "no tasks matched";

pub async fn run_tasks(tasks: &[Task], executor: &dyn TaskExecutor) -> EvalReport {
    let mut results = Vec::new();
    for task in tasks {
        eprintln!("eval: {}", task.id);
        results.push(run_one(task, executor).await);
    }
    EvalReport::new(results)
}

async fn run_one(task: &Task, executor: &dyn TaskExecutor) -> TaskResult {
    let workspace = match TaskWorkspace::prepare(task) {
        Ok(workspace) => workspace,
        Err(error) => return setup_failure(task, error),
    };
    let record = executor.execute(task, &workspace.prompt_for(task)).await;
    let failures = evaluate(task, &record, workspace.dir());
    workspace.cleanup();
    result_from(task, record, failures)
}

fn setup_failure(task: &Task, error: String) -> TaskResult {
    TaskResult {
        id: task.id.clone(),
        category: task.category.clone(),
        passed: false,
        failures: vec![format!("setup failed: {error}")],
        steps: 0,
        tools: Vec::new(),
        elapsed_secs: 0.0,
        answer: String::new(),
        provider_retries: 0,
        provider_wait_secs: 0.0,
    }
}

fn result_from(task: &Task, record: RunRecord, failures: Vec<String>) -> TaskResult {
    let answer = match record.answer {
        Ok(text) | Err(text) => text,
    };
    TaskResult {
        id: task.id.clone(),
        category: task.category.clone(),
        passed: failures.is_empty(),
        failures,
        steps: record.steps,
        tools: record.tools,
        elapsed_secs: record.elapsed_secs,
        answer: answer_preview(&answer),
        provider_retries: record.provider_retries,
        provider_wait_secs: record.provider_wait_secs,
    }
}

pub async fn run_eval(request: &EvalRequest) -> Result<String, String> {
    let tasks = select_tasks(load_tasks(&request.tasks)?, request.filter.as_deref());
    if tasks.is_empty() {
        return Err(NO_TASKS.to_string());
    }
    let executor = LiveExecutor::new(request.timeout_secs, request.model.clone());
    let report = run_tasks(&tasks, &executor).await;
    let written = write_report(&report, &request.out_dir)?;
    let files: Vec<String> = written
        .iter()
        .map(|path| path.display().to_string())
        .collect();
    let summary = format!(
        "{}\npassed {}/{}\nreport: {}",
        report.to_markdown(),
        report.passed,
        report.total,
        files.join(", ")
    );
    if report.all_passed() {
        return Ok(summary);
    }
    println!("{summary}");
    Err(format!("{} task(s) failed", report.total - report.passed))
}
