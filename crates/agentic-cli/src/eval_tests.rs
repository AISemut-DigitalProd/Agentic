use std::path::PathBuf;

use serde_json::json;

use crate::args::{Command, parse};
use crate::eval::check::evaluate;
use crate::eval::executor::RunRecord;
use crate::eval::request::parse_eval;
use crate::eval::run_files::trace_from_messages;
use crate::eval::task_set::{Criteria, Task, parse_tasks, select_tasks};

fn strings(items: &[&str]) -> Vec<String> {
    items.iter().map(|item| item.to_string()).collect()
}

fn record(answer: &str, tools: &[&str], steps: u32) -> RunRecord {
    RunRecord {
        answer: Ok(answer.to_string()),
        tools: strings(tools),
        steps,
        elapsed_secs: 0.1,
        timed_out: false,
        ..RunRecord::default()
    }
}

fn task_with(criteria: Criteria) -> Task {
    Task {
        id: "t".into(),
        category: "c".into(),
        prompt: "p".into(),
        criteria,
        ..Task::default()
    }
}

fn check(criteria: Criteria, record: RunRecord) -> Vec<String> {
    evaluate(
        &task_with(criteria),
        &record,
        &PathBuf::from("/nonexistent"),
    )
}

#[test]
fn answer_pattern_is_case_insensitive_and_can_be_forbidden() {
    let criteria = Criteria {
        answer_matches: strings(&["halo"]),
        answer_not_matches: strings(&["maaf"]),
        ..Criteria::default()
    };
    assert!(check(criteria.clone(), record("Halo, apa kabar", &[], 0)).is_empty());
    assert_eq!(check(criteria, record("Maaf, tidak bisa", &[], 0)).len(), 2);
}

#[test]
fn raw_json_and_reasoning_tags_fail_unless_json_allowed() {
    let none = Criteria::default();
    assert!(!check(none.clone(), record("{\"answer\": 4}", &[], 0)).is_empty());
    assert!(!check(none.clone(), record("<think>hmm</think> 4", &[], 0)).is_empty());
    assert!(check(none.clone(), record("The set is {1, 2, 3}", &[], 0)).is_empty());
    let allowed = Criteria {
        allow_json: true,
        ..Criteria::default()
    };
    assert!(check(allowed, record("{\"answer\": 4}", &[], 0)).is_empty());
}

#[test]
fn tool_usage_supports_alternatives_and_prohibitions() {
    let criteria = Criteria {
        tools_used: strings(&["web_search|web_extract"]),
        tools_not_used: strings(&["delete_file"]),
        ..Criteria::default()
    };
    assert!(check(criteria.clone(), record("ok", &["web_extract"], 2)).is_empty());
    assert_eq!(check(criteria.clone(), record("ok", &[], 0)).len(), 1);
    assert_eq!(
        check(criteria, record("ok", &["web_search", "delete_file"], 2)).len(),
        1
    );
}

#[test]
fn step_limit_is_enforced() {
    let criteria = Criteria {
        max_steps: Some(3),
        ..Criteria::default()
    };
    assert!(check(criteria.clone(), record("ok", &[], 3)).is_empty());
    assert!(!check(criteria, record("ok", &[], 4)).is_empty());
}

#[test]
fn run_error_fails_unless_the_task_allows_errors() {
    let failed = RunRecord {
        answer: Err("no key".into()),
        ..record("", &[], 0)
    };
    assert!(!check(Criteria::default(), failed.clone()).is_empty());
    let mut task = task_with(Criteria {
        answer_matches: strings(&["no key"]),
        ..Criteria::default()
    });
    task.allow_error = true;
    assert!(evaluate(&task, &failed, &PathBuf::new()).is_empty());
}

#[test]
fn timeout_always_fails() {
    let timed_out = RunRecord {
        timed_out: true,
        ..record("ok", &[], 0)
    };
    assert_eq!(check(Criteria::default(), timed_out), vec!["timed out"]);
}

#[test]
fn bad_pattern_is_reported_as_failure() {
    let criteria = Criteria {
        answer_matches: strings(&["("]),
        ..Criteria::default()
    };
    assert!(check(criteria, record("ok", &[], 0))[0].contains("bad pattern"));
}

#[test]
fn tasks_parse_filter_and_reject_incomplete_entries() {
    let text = json!([
        {"id": "greeting-id", "category": "greeting", "prompt": "halo"},
        {"id": "math-en", "category": "arithmetic", "prompt": "2+2"}
    ])
    .to_string();
    let tasks = parse_tasks(&text).unwrap();
    assert_eq!(tasks.len(), 2);
    assert_eq!(select_tasks(tasks.clone(), Some("GREET")).len(), 1);
    assert_eq!(select_tasks(tasks, None).len(), 2);
    assert!(parse_tasks(&json!([{"id": "x"}]).to_string()).is_err());
    assert!(parse_tasks("not json").is_err());
}

#[test]
fn eval_arguments_parse_with_defaults_and_overrides() {
    let defaults = parse_eval(&[]).unwrap();
    assert_eq!(defaults.timeout_secs, None);
    assert!(defaults.filter.is_none());
    let request = parse_eval(&strings(&[
        "--filter",
        "greeting",
        "--timeout-secs",
        "30",
        "--model",
        "m1",
    ]))
    .unwrap();
    assert_eq!(request.filter.as_deref(), Some("greeting"));
    assert_eq!(request.timeout_secs, Some(30));
    assert_eq!(request.model.as_deref(), Some("m1"));
    assert!(parse_eval(&strings(&["--timeout-secs", "0"])).is_err());
    assert!(parse_eval(&strings(&["--bogus", "1"])).is_err());
    assert!(parse_eval(&strings(&["--filter"])).is_err());
}

#[test]
fn eval_subcommand_is_registered_and_never_auto_approves() {
    let command = parse(&strings(&["eval", "--filter", "x"])).unwrap();
    assert!(matches!(command, Command::Eval(_)));
    assert!(!command.yes());
}

#[test]
fn trace_reads_tool_names_from_results_or_falls_back_to_calls() {
    let named = vec![
        json!({"role": "tool", "tool_call_id": "1", "name": "web_search", "content": "x"}),
        json!({"role": "tool", "tool_call_id": "2", "content": "y"}),
    ];
    assert_eq!(trace_from_messages(&named, 2).tools, vec!["web_search"]);
    let legacy = vec![json!({
        "role": "assistant",
        "tool_calls": [{"id": "1", "function": {"name": "run_code"}}]
    })];
    assert_eq!(trace_from_messages(&legacy, 1).tools, vec!["run_code"]);
}
