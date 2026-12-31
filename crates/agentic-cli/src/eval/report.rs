use std::fs;
use std::path::{Path, PathBuf};

use agentic_core::checkpoint::unix_seconds;
use serde::Serialize;

const REPORT_PREFIX: &str = "eval-report-";
const ANSWER_PREVIEW_CHARS: usize = 160;

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct TaskResult {
    pub id: String,
    pub category: String,
    pub passed: bool,
    pub failures: Vec<String>,
    pub steps: u32,
    pub tools: Vec<String>,
    pub elapsed_secs: f64,
    pub answer: String,
    pub provider_retries: u32,
    pub provider_wait_secs: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct EvalReport {
    pub started_at: u64,
    pub total: usize,
    pub passed: usize,
    pub results: Vec<TaskResult>,
}

impl EvalReport {
    pub fn new(results: Vec<TaskResult>) -> Self {
        Self {
            started_at: unix_seconds(),
            total: results.len(),
            passed: results.iter().filter(|result| result.passed).count(),
            results,
        }
    }

    pub fn all_passed(&self) -> bool {
        self.passed == self.total
    }

    pub fn to_json(&self) -> String {
        serde_json::to_string_pretty(self).unwrap_or_default()
    }

    pub fn to_markdown(&self) -> String {
        let mut lines = vec![
            format!("# Eval report ({}/{} passed)", self.passed, self.total),
            String::new(),
            "| Task | Category | Result | Steps | Secs | Provider retries / wait secs | Tools | Failures |".to_string(),
            "| --- | --- | --- | --- | --- | --- | --- | --- |".to_string(),
        ];
        lines.extend(self.results.iter().map(markdown_row));
        lines.push(String::new());
        lines.join("\n")
    }
}

fn cell(text: &str) -> String {
    let flat: String = text
        .chars()
        .map(|c| if c == '\n' { ' ' } else { c })
        .collect();
    flat.replace('|', "/")
}

fn markdown_row(result: &TaskResult) -> String {
    let mark = if result.passed { "PASS" } else { "FAIL" };
    format!(
        "| {} | {} | {mark} | {} | {:.1} | {} / {:.1} | {} | {} |",
        result.id,
        result.category,
        result.steps,
        result.elapsed_secs,
        result.provider_retries,
        result.provider_wait_secs,
        cell(&result.tools.join(", ")),
        cell(&result.failures.join("; ")),
    )
}

pub fn answer_preview(answer: &str) -> String {
    answer.chars().take(ANSWER_PREVIEW_CHARS).collect()
}

pub fn write_report(report: &EvalReport, dir: &Path) -> Result<Vec<PathBuf>, String> {
    fs::create_dir_all(dir).map_err(|error| error.to_string())?;
    let stem = format!("{REPORT_PREFIX}{}", report.started_at);
    let markdown = dir.join(format!("{stem}.md"));
    let json = dir.join(format!("{stem}.json"));
    fs::write(&markdown, report.to_markdown()).map_err(|error| error.to_string())?;
    fs::write(&json, report.to_json()).map_err(|error| error.to_string())?;
    Ok(vec![markdown, json])
}
