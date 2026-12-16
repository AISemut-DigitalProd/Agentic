use serde_json::{Value, json};

use super::builder::tool;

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
                "timeout_secs": { "type": "integer", "minimum": 1, "maximum": 30 }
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
    ]
}
