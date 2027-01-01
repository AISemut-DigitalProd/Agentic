use serde_json::{Value, json};

use super::builder::tool;

pub(super) fn swe_tools() -> Vec<Value> {
    vec![
        tool(
            "repo_map",
            "Index workspace repository structure, AGENTS.md/manifests, top code symbols (Rust/TS/JS/Python/Go), and optional ripgrep cross-file references.",
            json!({
                "path": { "type": "string", "description": "Optional workspace directory (defaults to IDE/active workspace)" },
                "query": { "type": "string", "description": "Optional symbol or identifier to search references for" },
                "max_files": { "type": "integer", "description": "Maximum files to index (default 60)" }
            }),
            &[],
        ),
        tool(
            "apply_multi_patch",
            "Atomically apply a multi-file refactoring batch (create, write, replace, rename, delete). Validates every operation first; rolls back all files if any edit fails.",
            json!({
                "path": { "type": "string", "description": "Optional workspace directory" },
                "ops": {
                    "type": "array",
                    "items": {
                        "type": "object",
                        "properties": {
                            "op": { "type": "string", "enum": ["create", "write", "replace", "rename", "delete"] },
                            "path": { "type": "string" },
                            "from": { "type": "string" },
                            "to": { "type": "string" },
                            "find": { "type": "string" },
                            "replace": { "type": "string" },
                            "replace_all": { "type": "boolean" },
                            "content": { "type": "string" },
                            "overwrite": { "type": "boolean" }
                        },
                        "required": ["op"]
                    }
                }
            }),
            &["ops"],
        ),
        tool(
            "swe_autonomous_run",
            "Start a long-running autonomous Edit->Test->Fix engineering thread inside an isolated Git worktree, visible live in the Review Queue UI.",
            json!({
                "title": { "type": "string" },
                "goal": { "type": "string" },
                "workspace": { "type": "string" },
                "base_branch": { "type": "string" },
                "verify_cmd": { "type": "string" },
                "max_cycles": { "type": "integer", "description": "1 to 50 autonomous cycles (default 15)" },
                "use_worktree": { "type": "boolean", "description": "Isolate in a dedicated git worktree (default true)" }
            }),
            &["goal"],
        ),
    ]
}
