use crate::eval::check::evaluate;
use crate::eval::executor::RunRecord;
use crate::eval::task_set::{Criteria, FileCheck, SetupFile, Task};
use crate::eval::workspace::TaskWorkspace;

fn task_with(criteria: Criteria) -> Task {
    Task {
        id: "t".into(),
        prompt: "p".into(),
        criteria,
        ..Task::default()
    }
}

fn record(answer: &str, tools: &[&str], steps: u32) -> RunRecord {
    RunRecord {
        answer: Ok(answer.to_string()),
        tools: tools.iter().map(|tool| tool.to_string()).collect(),
        steps,
        elapsed_secs: 0.1,
        timed_out: false,
        ..RunRecord::default()
    }
}

#[test]
fn file_checks_read_the_task_workspace() {
    let root = tempfile::tempdir().unwrap();
    let mut task = task_with(Criteria {
        files_match: vec![FileCheck {
            path: "out.txt".into(),
            pattern: "hello".into(),
        }],
        ..Criteria::default()
    });
    task.setup = vec![SetupFile {
        path: "out.txt".into(),
        content: "Hello world".into(),
    }];
    let workspace = TaskWorkspace::prepare_under(root.path(), &task).unwrap();
    assert!(evaluate(&task, &record("ok", &[], 0), workspace.dir()).is_empty());
    task.criteria.files_match[0].pattern = "absent".into();
    assert!(!evaluate(&task, &record("ok", &[], 0), workspace.dir()).is_empty());
    task.criteria.files_match[0].path = "missing.txt".into();
    assert!(evaluate(&task, &record("ok", &[], 0), workspace.dir())[0].contains("missing"));
}

#[test]
fn workspace_substitutes_dir_in_prompt_and_cleans_up() {
    let root = tempfile::tempdir().unwrap();
    let mut task = task_with(Criteria::default());
    task.prompt = "write to {dir}/a.txt".into();
    let workspace = TaskWorkspace::prepare_under(root.path(), &task).unwrap();
    let dir = workspace.dir().to_path_buf();
    assert_eq!(workspace.prompt_for(&task), "write to eval-tasks/t/a.txt");
    assert!(dir.is_dir());
    workspace.cleanup();
    assert!(!dir.exists());
}
