use serde_json::{Value, json};

pub const MAX_PYTHON_RETRIES: u32 = 5;
pub const RUN_CODE_OUTPUT_CHARS: usize = 6000;
const SUCCESS: &str = "success";
const NETWORK_PATTERNS: [&str; 11] = [
    "urlerror",
    "gaierror",
    "operation not permitted",
    "nodename nor servname",
    "network is unreachable",
    "connectionerror",
    "connection refused",
    "name or service not known",
    "temporary failure in name resolution",
    "no route to host",
    "urllib",
];
use crate::ui_text;

const OFFLINE_HINT: &str = "SANDBOX OFFLINE: the code failed while trying to access the network (urllib/requests/socket), but execute_python runs offline without internet. Do NOT retry network code or change the URL. Fetch data with web_extract or web_search first, then process/visualize it with render_openui or render_html.";
const MODULE_HINT: &str = "MODULE NOT AVAILABLE: the sandbox only provides the Python standard library (no third-party matplotlib/requests/pandas/numpy). Do NOT retry the same import. Use the standard library, or build visualizations with render_openui/render_html.";

pub fn succeeded(result: &Value) -> bool {
    result["status"].as_str() == Some(SUCCESS)
}

pub fn python_failure_hint(result: &Value) -> Option<(&'static str, &'static str)> {
    let text = result.to_string().to_ascii_lowercase();
    if NETWORK_PATTERNS
        .iter()
        .any(|pattern| text.contains(pattern))
    {
        return Some((ui_text::OFFLINE_LOG, OFFLINE_HINT));
    }
    if text.contains("no module named") || text.contains("modulenotfounderror") {
        return Some((ui_text::MODULE_LOG, MODULE_HINT));
    }
    None
}

pub fn run_code_output(result: &Value) -> Result<String, String> {
    let stdout = result["stdout"].as_str().unwrap_or_default().trim();
    let stderr = result["stderr"].as_str().unwrap_or_default().trim();
    let output = match (stdout, stderr) {
        ("", "") => format!("exit {}", result["exit_code"]),
        ("", stderr) => stderr.to_owned(),
        (stdout, "") => stdout.to_owned(),
        (stdout, stderr) => format!("{stdout}\n[stderr] {stderr}"),
    };
    let output: String = output.chars().take(RUN_CODE_OUTPUT_CHARS).collect();
    if succeeded(result) {
        Ok(output)
    } else {
        Err(output)
    }
}

pub fn code_failure(message: &str) -> Value {
    json!({
        "status": "error", "stdout": "", "stderr": message,
        "exit_code": null, "timed_out": false, "generated_files": []
    })
}

pub fn helper_failure(stage: &str, message: &str) -> Value {
    json!({"status": "error", "stage": stage, "stderr": message})
}
