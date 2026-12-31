use crate::eval::executor::{RecordFuture, RunRecord, TaskExecutor};
use crate::eval::report::{EvalReport, write_report};
use crate::eval::run_tasks;
use crate::eval::task_set::{Criteria, Task};

struct FakeExecutor;

impl TaskExecutor for FakeExecutor {
    fn execute<'a>(&'a self, task: &'a Task, _prompt: &'a str) -> RecordFuture<'a> {
        let answer = if task.id == "good" { "hello" } else { "nope" };
        Box::pin(async move {
            RunRecord {
                answer: Ok(answer.to_string()),
                tools: Vec::new(),
                steps: 1,
                elapsed_secs: 0.1,
                timed_out: false,
                ..RunRecord::default()
            }
        })
    }
}

#[tokio::test]
async fn run_tasks_builds_report_and_writes_files() {
    let pass = Criteria {
        answer_matches: vec!["hello".to_string()],
        ..Criteria::default()
    };
    let tasks: Vec<Task> = ["good", "bad"]
        .iter()
        .map(|id| Task {
            id: id.to_string(),
            criteria: pass.clone(),
            ..Task::default()
        })
        .collect();
    let report = run_tasks(&tasks, &FakeExecutor).await;
    assert_eq!((report.passed, report.total), (1, 2));
    assert!(!report.all_passed());
    let markdown = report.to_markdown();
    assert!(markdown.contains("| good |  | PASS"));
    assert!(markdown.contains("| bad |  | FAIL"));
    let dir = tempfile::tempdir().unwrap();
    let written = write_report(&report, dir.path()).unwrap();
    assert_eq!(written.len(), 2);
    let parsed: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&written[1]).unwrap()).unwrap();
    assert_eq!(parsed["passed"], 1);
}

#[test]
fn empty_report_counts_as_all_passed_with_zero_total() {
    let report = EvalReport::new(Vec::new());
    assert_eq!(report.total, 0);
    assert!(report.all_passed());
}
