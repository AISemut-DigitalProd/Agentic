use serde_json::{Value, json};

use super::builder::tool;
use crate::files::{MAX_FIND_LIMIT, MIN_FIND_LIMIT};

pub(super) fn file_tools() -> Vec<Value> {
    vec![
        tool(
            "read_file",
            "Read a file inside AISemut_Agentic workspace (or artifacts/<name>).",
            json!({
                "path": { "type": "string" },
                "start_line": { "type": "integer" },
                "end_line": { "type": "integer" }
            }),
            &["path"],
        ),
        tool(
            "write_file",
            "Write a file inside AISemut_Agentic workspace (or artifacts/<name>).",
            json!({
                "path": { "type": "string" },
                "content": { "type": "string" }
            }),
            &["path", "content"],
        ),
        tool(
            "patch_file",
            "Replace a specific text block in a file inside AISemut_Agentic workspace.",
            json!({
                "path": { "type": "string" },
                "target": { "type": "string" },
                "replacement": { "type": "string" }
            }),
            &["path", "target", "replacement"],
        ),
        tool(
            "list_dir",
            "List files and folders inside AISemut_Agentic workspace.",
            json!({
                "path": { "type": "string" }
            }),
            &[],
        ),
        tool(
            "search_files",
            "Search text across files inside AISemut_Agentic workspace.",
            json!({
                "query": { "type": "string" },
                "path": { "type": "string" }
            }),
            &["query"],
        ),
    ]
}

pub(super) fn file_desktop_tools() -> Vec<Value> {
    vec![
        tool(
            "find_files",
            "Find files/folders by name inside Home, Desktop, Documents or Downloads. Names only, never file contents; requires approval.",
            json!({
                "query": { "type": "string" },
                "path": { "type": "string", "description": "Folder inside an allowed root; defaults to Home" },
                "limit": { "type": "integer", "minimum": MIN_FIND_LIMIT, "maximum": MAX_FIND_LIMIT }
            }),
            &["query"],
        ),
        tool(
            "organize_files",
            "Move, copy, rename or create folders inside Home, Desktop, Documents or Downloads. Rejects '..' and symlinks, never deletes, requires approval.",
            json!({
                "action": { "type": "string", "enum": ["move", "copy", "rename", "mkdir"] },
                "from": { "type": "string", "description": "Source path (unused by mkdir)" },
                "to": { "type": "string", "description": "Destination path or new folder" },
                "overwrite": { "type": "boolean" }
            }),
            &["action", "from", "to"],
        ),
        tool(
            "open_app",
            "Open a desktop application by name or .desktop entry. Requires approval.",
            json!({
                "name_or_path": { "type": "string" }
            }),
            &["name_or_path"],
        ),
        tool(
            "open_path",
            "Open a file or folder with its default desktop app (allowed folders only). Requires approval.",
            json!({
                "path": { "type": "string" }
            }),
            &["path"],
        ),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn find_files_schema_matches_constants() {
        let tools = file_desktop_tools();
        let limit = tools
            .iter()
            .find(|tool| tool["function"]["name"] == "find_files")
            .map(|tool| tool["function"]["parameters"]["properties"]["limit"].clone())
            .expect("tool present");
        assert_eq!(limit["minimum"], MIN_FIND_LIMIT);
        assert_eq!(limit["maximum"], MAX_FIND_LIMIT);
    }
}
