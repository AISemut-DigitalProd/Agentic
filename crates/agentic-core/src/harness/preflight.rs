use serde::{Deserialize, Serialize};

pub const MAX_PREFLIGHT_CHARS: usize = 560;
const NONE_LABEL: &str = "none";
const ELLIPSIS: char = '…';

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PreflightReport {
    pub models_count: usize,
    pub orchestration_mode: String,
    pub orchestrator_label: String,
    pub worker_labels: Vec<String>,
    pub python_sandbox: String,
    pub opencli_available: bool,
    pub paperbanana_available: bool,
    pub fibo_available: bool,
    pub vector_clis: Vec<String>,
    pub mcp_servers_count: usize,
    pub skills_count: usize,
}

pub fn format_preflight(report: &PreflightReport) -> String {
    let lead = or_none(report.orchestrator_label.trim());
    let workers = if report.worker_labels.is_empty() {
        NONE_LABEL.to_string()
    } else {
        report.worker_labels.join("+")
    };
    let opencli = pick(report.opencli_available, "installed", "missing");
    let paperbanana = pick(report.paperbanana_available, "installed", "builtin-svg");
    let python = match report.python_sandbox.trim() {
        "" => "unavailable",
        sandbox => sandbox,
    };
    let fibo = pick(report.fibo_available, "ready", "schema-only");
    let vectors = if report.vector_clis.is_empty() {
        "builtin".to_string()
    } else {
        format!("builtin+{}", report.vector_clis.join("+"))
    };
    let text = format!(
        "[PREFLIGHT] models={}; mode={}, lead={lead}, workers={workers}; python={python}; opencli={opencli}; paperbanana={paperbanana}; fibo={fibo}; vectors={vectors}; mcp={} servers; skills={}. Use only these capabilities; never attempt what is marked unavailable.",
        report.models_count,
        report.orchestration_mode.trim(),
        report.mcp_servers_count,
        report.skills_count
    );
    truncate_chars(text, MAX_PREFLIGHT_CHARS)
}

fn or_none(label: &str) -> String {
    if label.is_empty() {
        NONE_LABEL.to_string()
    } else {
        label.to_string()
    }
}

fn pick(flag: bool, yes: &'static str, no: &'static str) -> &'static str {
    if flag { yes } else { no }
}

fn truncate_chars(text: String, max: usize) -> String {
    if text.chars().count() <= max {
        return text;
    }
    let mut short: String = text.chars().take(max.saturating_sub(1)).collect();
    short.push(ELLIPSIS);
    short
}
