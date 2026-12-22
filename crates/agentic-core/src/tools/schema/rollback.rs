use serde_json::{Value, json};

use super::builder::tool;

pub(super) fn rollback_tools() -> Vec<Value> {
    vec![tool(
        "rollback",
        "Undo this session's file changes using automatic checkpoints taken before write_file, patch_file and organize_files. op=list (default) shows the checkpoints. op=to_step needs step: restores every file changed from that step onward to its state before that step and removes files created since, then forgets the later checkpoints.",
        json!({
            "op": { "type": "string", "enum": ["list", "to_step"] },
            "step": { "type": "integer", "description": "Checkpoint step number from op=list, required for op=to_step" }
        }),
        &[],
    )]
}
