use agentic_core::checkpoint::{RunStore, RunSummary};
use agentic_core::settings::AppPaths;

pub const RUNS_LIMIT: usize = 20;
pub const NO_RUNS: &str = "no saved runs";
const TASK_CHARS: usize = 60;
const DONE_LABEL: &str = "done";
const OPEN_LABEL: &str = "open";

fn line(run: &RunSummary) -> String {
    let state = if run.done { DONE_LABEL } else { OPEN_LABEL };
    let task: String = run.task.split_whitespace().collect::<Vec<_>>().join(" ");
    let task: String = task.chars().take(TASK_CHARS).collect();
    format!("{}\t{state}\t{}\t{task}", run.id(), run.step)
}

pub fn list_runs(store: &RunStore) -> String {
    let lines: Vec<String> = store.runs().iter().take(RUNS_LIMIT).map(line).collect();
    match lines.is_empty() {
        true => NO_RUNS.to_string(),
        false => lines.join("\n"),
    }
}

pub fn run_runs(paths: &AppPaths) -> String {
    list_runs(&RunStore::at(paths.runs_dir()))
}
