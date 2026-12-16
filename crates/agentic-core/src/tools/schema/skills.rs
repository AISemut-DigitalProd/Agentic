use serde_json::{Value, json};

use super::builder::tool;

pub(super) fn skill_tools() -> Vec<Value> {
    vec![
        tool(
            "list_skills",
            "List all installed markdown skills.",
            json!({}),
            &[],
        ),
        tool(
            "search_skills",
            "Search installed skills by keyword.",
            json!({
                "query": { "type": "string" }
            }),
            &["query"],
        ),
        tool(
            "use_skill",
            "Load the full instructions of a named skill.",
            json!({
                "name": { "type": "string" }
            }),
            &["name"],
        ),
        tool(
            "create_skill",
            "Create or update a reusable markdown skill.",
            json!({
                "name": { "type": "string" },
                "content": { "type": "string" }
            }),
            &["name", "content"],
        ),
        tool(
            "learn_skill",
            "Crystallize a newly learned reusable procedure into a structured skill (frontmatter, steps, verification, pitfalls).",
            json!({
                "name": { "type": "string" },
                "description": { "type": "string" },
                "tags": { "type": "array", "items": { "type": "string" } },
                "steps": { "type": "array", "items": { "type": "string" } },
                "verification": { "type": "string" },
                "pitfalls": { "type": "array", "items": { "type": "string" } }
            }),
            &["name", "description", "steps"],
        ),
        tool(
            "evolve_skill",
            "Improve an existing skill with a lesson/fix discovered during this run and bump its revision count.",
            json!({
                "name": { "type": "string" },
                "lesson": { "type": "string" },
                "target": { "type": "string" },
                "replacement": { "type": "string" }
            }),
            &["name", "lesson"],
        ),
        tool(
            "patch_skill",
            "Surgically patch an existing AISemut_Agentic skill markdown file.",
            json!({
                "name": { "type": "string" },
                "target": { "type": "string" },
                "replacement": { "type": "string" }
            }),
            &["name", "target", "replacement"],
        ),
        tool(
            "skill_stats",
            "Show skill usage and success/failure statistics.",
            json!({}),
            &[],
        ),
        tool(
            "install_skill",
            "Install a skill from a GitHub raw/blob URL.",
            json!({
                "name": { "type": "string" },
                "url": { "type": "string" }
            }),
            &["name", "url"],
        ),
        tool(
            "delete_skill",
            "Delete a skill by name.",
            json!({
                "name": { "type": "string" }
            }),
            &["name"],
        ),
    ]
}
