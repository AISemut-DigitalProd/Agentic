use serde_json::{Value, json};

use super::builder::tool;
use crate::code::{RUST_MAX_TIMEOUT, RUST_MIN_TIMEOUT};

pub(super) fn code_tools() -> Vec<Value> {
    vec![
        tool(
            "run_code",
            "Run sandboxed Python in the shared AISemut_Agentic workspace with a timeout.",
            json!({
                "code": { "type": "string" },
                "timeout_secs": { "type": "integer" }
            }),
            &["code"],
        ),
        tool(
            "execute_python",
            "Run Python in this agent session's isolated workspace. Returns stdout, stderr, exit code and generated files. Modules saved with write_file under pyhelpers/ are importable (workspace + pyhelpers are on sys.path, read-only; stdlib wins name clashes). Use for calculations, data analysis, helper scripts and charts.",
            json!({
                "code": { "type": "string" },
                "timeout_secs": { "type": "integer" }
            }),
            &["code"],
        ),
        tool(
            "execute_rust",
            "Compile and run a standalone Rust standard-library program when Rust fits a bounded calculation or text transformation. Pass text through stdin. Returns stdout, stderr and compile/run status. No network, project access, Cargo packages, or output files.",
            json!({
                "code": { "type": "string" },
                "input": { "type": "string" },
                "timeout_secs": { "type": "integer", "minimum": RUST_MIN_TIMEOUT, "maximum": RUST_MAX_TIMEOUT }
            }),
            &["code"],
        ),
        tool(
            "list_workspace_files",
            "List files generated or saved in this agent session's Python workspace.",
            json!({}),
            &[],
        ),
        tool(
            "read_file_preview",
            "Preview the first lines of a CSV, JSON, TXT or other text file in the session workspace.",
            json!({
                "filename": { "type": "string" },
                "max_lines": { "type": "integer" }
            }),
            &["filename"],
        ),
        tool(
            "shell_start",
            "Start a long-running shell command (dev server, watcher, build, test loop) in the background inside the network-less sandbox and return a handle at once. Needs the same approval as other code execution. Read its new output with shell_output and stop it with shell_kill. At most 4 run at once and all are killed when the run ends.",
            json!({ "command": { "type": "string" } }),
            &["command"],
        ),
        tool(
            "shell_output",
            "Read the output a background shell process produced since the last read, plus its status (running, exit code, killed). Without a handle, list every background process of this run.",
            json!({ "handle": { "type": "string" } }),
            &[],
        ),
        tool(
            "shell_kill",
            "Stop a background shell process by handle and return its final output and status.",
            json!({ "handle": { "type": "string" } }),
            &["handle"],
        ),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn execute_rust_schema_matches_constants() {
        let tools = code_tools();
        let timeout = tools
            .iter()
            .find(|tool| tool["function"]["name"] == "execute_rust")
            .map(|tool| tool["function"]["parameters"]["properties"]["timeout_secs"].clone())
            .expect("tool present");
        assert_eq!(timeout["minimum"], RUST_MIN_TIMEOUT);
        assert_eq!(timeout["maximum"], RUST_MAX_TIMEOUT);
    }
}
