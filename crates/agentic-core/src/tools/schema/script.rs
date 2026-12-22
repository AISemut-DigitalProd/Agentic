use serde_json::{Value, json};

use super::builder::tool;
use crate::code::SCRIPT_MAX_TIMEOUT;

pub(super) fn script_tools() -> Vec<Value> {
    vec![tool(
        "run_script",
        "Run a Python or sh script in a network-less sandbox that can call agent tools in a loop. Python scripts call tool(name, **args), which returns a dict. Each call is checked against the approval gate. Use it to batch many tool calls into one step. Limits: 100 calls and 64 KiB of output per script.",
        json!({
            "language": { "type": "string", "enum": ["python", "sh"] },
            "code": { "type": "string" },
            "timeout_secs": { "type": "integer", "minimum": 1, "maximum": SCRIPT_MAX_TIMEOUT }
        }),
        &["code"],
    )]
}
