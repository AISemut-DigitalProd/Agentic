use serde_json::Value;

use crate::write_approval::{SkillWrite, Subsystem};

pub(super) const REMEMBER_TOOL: &str = "remember";
pub(super) const MEMORY_TOOL: &str = "memory";
pub(super) const COMMIT_SKILL_TOOL: &str = "commit_skill";
pub(super) const CREATE_SKILL_TOOL: &str = "create_skill";
const ADD_OP: &str = "add";
const DEFAULT_OP: &str = "list";
const MEMORY_WRITE_OPS: [&str; 3] = ["add", "replace", "remove"];
const TEXT_WRITE_OPS: [&str; 2] = ["add", "replace"];
const SKILL_TOOLS: [&str; 6] = [
    CREATE_SKILL_TOOL,
    COMMIT_SKILL_TOOL,
    "learn_skill",
    "evolve_skill",
    "patch_skill",
    "delete_skill",
];
const SUMMARY_CHARS: usize = 120;

fn memory_op<'a>(name: &str, action: &'a Value) -> Option<&'a str> {
    match name {
        REMEMBER_TOOL => Some(ADD_OP),
        MEMORY_TOOL => Some(action["op"].as_str().unwrap_or(DEFAULT_OP)),
        _ => None,
    }
}

pub(super) fn gated_subsystem(name: &str, action: &Value) -> Option<Subsystem> {
    if SKILL_TOOLS.contains(&name) {
        return Some(Subsystem::Skills);
    }
    memory_op(name, action)
        .filter(|op| MEMORY_WRITE_OPS.contains(op))
        .map(|_| Subsystem::Memory)
}

pub(super) fn writes_memory_text(name: &str, action: &Value) -> bool {
    memory_op(name, action).is_some_and(|op| TEXT_WRITE_OPS.contains(&op))
}

fn text_arg<'a>(action: &'a Value, key: &str) -> &'a str {
    action[key].as_str().unwrap_or_default()
}

fn clip(text: &str) -> String {
    text.chars().take(SUMMARY_CHARS).collect()
}

pub(super) fn write_summary(name: &str, action: &Value) -> String {
    let skill = text_arg(action, "name");
    match name {
        CREATE_SKILL_TOOL => SkillWrite::Create {
            name: skill,
            content: action["content"]
                .as_str()
                .unwrap_or_else(|| text_arg(action, "body")),
        }
        .gist(),
        "patch_skill" => SkillWrite::Patch {
            name: skill,
            old: text_arg(action, "target"),
            new: text_arg(action, "replacement"),
        }
        .gist(),
        "delete_skill" => SkillWrite::Delete { name: skill }.gist(),
        COMMIT_SKILL_TOOL => "commit skill draft".to_string(),
        _ if SKILL_TOOLS.contains(&name) => format!("{name} '{skill}'"),
        _ => format!(
            "memory {}: {}",
            memory_op(name, action).unwrap_or(DEFAULT_OP),
            clip(text_arg(action, "text"))
        ),
    }
}
