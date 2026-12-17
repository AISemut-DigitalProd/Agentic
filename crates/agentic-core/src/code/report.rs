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
const OFFLINE_LOG: &str =
    "🐍 execute_python: error (sandbox offline — gunakan web_extract/web_search)";
const OFFLINE_HINT: &str = "SANDBOX OFFLINE: kode gagal karena mencoba akses jaringan (urllib/requests/socket), padahal execute_python berjalan offline tanpa internet. JANGAN ulangi kode jaringan atau mengubah URL. Ambil data lewat web_extract atau web_search lebih dulu, lalu olah/visualisasikan dengan render_openui atau render_html.";
const MODULE_LOG: &str =
    "🐍 execute_python: error (modul tidak tersedia — gunakan stdlib/render_openui/render_html)";
const MODULE_HINT: &str = "MODUL TIDAK TERSEDIA: sandbox hanya memiliki Python stdlib (tanpa matplotlib/requests/pandas/numpy pihak ketiga). JANGAN retry import yang sama. Gunakan stdlib, atau buat visualisasi lewat render_openui/render_html.";

pub fn succeeded(result: &Value) -> bool {
    result["status"].as_str() == Some(SUCCESS)
}

pub fn python_failure_hint(result: &Value) -> Option<(&'static str, &'static str)> {
    let text = result.to_string().to_ascii_lowercase();
    if NETWORK_PATTERNS
        .iter()
        .any(|pattern| text.contains(pattern))
    {
        return Some((OFFLINE_LOG, OFFLINE_HINT));
    }
    if text.contains("no module named") || text.contains("modulenotfounderror") {
        return Some((MODULE_LOG, MODULE_HINT));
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
