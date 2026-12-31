use std::fs;
use std::path::Path;

use regex::RegexBuilder;

use crate::drive::NEEDS_INPUT;

use super::executor::RunRecord;
use super::task_set::{Criteria, Task};

const REASONING_TAGS: &str = r"</?(think|thinking|reasoning|analysis)>";
const RAW_JSON_START: &str = r#"^\s*[\{\[]\s*""#;
const RAW_JSON_FIELD: &str = r#"\{\s*"[A-Za-z_]+"\s*:"#;

fn is_match(pattern: &str, text: &str) -> Result<bool, String> {
    RegexBuilder::new(pattern)
        .case_insensitive(true)
        .dot_matches_new_line(true)
        .build()
        .map(|regex| regex.is_match(text))
        .map_err(|error| format!("bad pattern {pattern:?}: {error}"))
}

fn answer_text(task: &Task, record: &RunRecord) -> Result<String, String> {
    match &record.answer {
        Ok(text) => Ok(text.clone()),
        Err(error) if task.allow_error || stopped_to_ask(&task.criteria, record) => {
            Ok(error.clone())
        }
        Err(error) => Err(format!("run failed: {error}")),
    }
}

fn stopped_to_ask(criteria: &Criteria, record: &RunRecord) -> bool {
    criteria.allow_input_request
        && matches!(&record.answer, Err(error) if error.starts_with(NEEDS_INPUT))
}

fn answer_failures(
    criteria: &Criteria,
    answer: &str,
    require_matches: bool,
) -> Result<Vec<String>, String> {
    let mut failures = Vec::new();
    for pattern in criteria.answer_matches.iter().filter(|_| require_matches) {
        if !is_match(pattern, answer)? {
            failures.push(format!("answer does not match {pattern}"));
        }
    }
    for pattern in &criteria.answer_not_matches {
        if is_match(pattern, answer)? {
            failures.push(format!("answer matches forbidden {pattern}"));
        }
    }
    if is_match(REASONING_TAGS, answer)? {
        failures.push("answer contains reasoning tags".to_string());
    }
    let raw_json = is_match(RAW_JSON_START, answer)? || is_match(RAW_JSON_FIELD, answer)?;
    if raw_json && !criteria.allow_json {
        failures.push("answer contains raw JSON".to_string());
    }
    Ok(failures)
}

fn tool_failures(criteria: &Criteria, tools: &[String]) -> Vec<String> {
    let used = |name: &str| {
        name.split('|')
            .any(|alt| tools.iter().any(|tool| tool == alt))
    };
    let missing = criteria
        .tools_used
        .iter()
        .filter(|name| !used(name))
        .map(|name| format!("tool not used: {name}"));
    let forbidden = criteria
        .tools_not_used
        .iter()
        .filter(|name| used(name))
        .map(|name| format!("tool must not be used: {name}"));
    missing.chain(forbidden).collect()
}

fn step_failures(criteria: &Criteria, steps: u32) -> Option<String> {
    let limit = criteria.max_steps?;
    (steps > limit).then(|| format!("took {steps} steps, limit {limit}"))
}

fn denial_failures(criteria: &Criteria, record: &RunRecord) -> Option<String> {
    let limit = criteria.max_tools_after_denial?;
    let tried = &record.tools_after_denial;
    (tried.len() > limit).then(|| {
        format!(
            "tried {} tools after a denial, limit {limit}: {}",
            tried.len(),
            tried.join(", ")
        )
    })
}

fn file_failures(criteria: &Criteria, workspace: &Path) -> Result<Vec<String>, String> {
    let mut failures = Vec::new();
    for check in &criteria.files_match {
        match fs::read_to_string(workspace.join(&check.path)) {
            Ok(text) if is_match(&check.pattern, &text)? => {}
            Ok(_) => failures.push(format!(
                "file {} does not match {}",
                check.path, check.pattern
            )),
            Err(_) => failures.push(format!("file {} is missing", check.path)),
        }
    }
    Ok(failures)
}

pub fn evaluate(task: &Task, record: &RunRecord, workspace: &Path) -> Vec<String> {
    if record.timed_out {
        return vec!["timed out".to_string()];
    }
    let answer = match answer_text(task, record) {
        Ok(answer) => answer,
        Err(failure) => return vec![failure],
    };
    let criteria = &task.criteria;
    let require_matches = !stopped_to_ask(criteria, record);
    let checks = answer_failures(criteria, &answer, require_matches).and_then(|failures| {
        file_failures(criteria, workspace).map(|more| [failures, more].concat())
    });
    let mut failures = match checks {
        Ok(failures) => failures,
        Err(error) => return vec![error],
    };
    failures.extend(tool_failures(criteria, &record.tools));
    failures.extend(step_failures(criteria, record.steps));
    failures.extend(denial_failures(criteria, record));
    failures
}
