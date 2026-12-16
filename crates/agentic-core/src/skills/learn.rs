use std::fs;
use std::path::PathBuf;

use super::library::{SkillLibrary, is_safe_name};
use crate::checkpoint::unix_seconds;
use crate::settings::write_private;

const MAX_SLUG_PARTS: usize = 8;
const MAX_TAGS: usize = 8;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LearnedSkill {
    pub description: String,
    pub tags: Vec<String>,
    pub steps: Vec<String>,
    pub verification: String,
    pub pitfalls: Vec<String>,
}

pub fn skill_slug(name: &str) -> Option<String> {
    let name = name.trim();
    if !is_safe_name(name) {
        return None;
    }
    let lowered: String = name
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() {
                c.to_ascii_lowercase()
            } else {
                '-'
            }
        })
        .collect();
    let slug = lowered
        .split('-')
        .filter(|part| !part.is_empty())
        .take(MAX_SLUG_PARTS)
        .collect::<Vec<_>>()
        .join("-");
    (!slug.is_empty()).then_some(slug)
}

pub fn skill_markdown(slug: &str, skill: &LearnedSkill) -> String {
    let tags = skill
        .tags
        .iter()
        .map(|tag| yaml_safe(tag).replace([',', '[', ']'], "-"))
        .filter(|tag| !tag.is_empty())
        .take(MAX_TAGS)
        .collect::<Vec<_>>()
        .join(", ");
    let description = yaml_safe(&skill.description);
    let mut out = format!(
        "---\nname: {slug}\ndescription: {description}\ntags: [{tags}]\nlearned: true\nupdated_at: {}\n---\n\n# {slug}\n\n{description}\n\n## Steps\n",
        unix_seconds()
    );
    out.push_str(&numbered(&skill.steps));
    out.push_str("\n## Verification\n");
    out.push_str(&verification(&skill.verification));
    out.push_str("\n## Pitfalls & Lessons\n");
    out.push_str(&pitfalls(&skill.pitfalls));
    out
}

impl SkillLibrary {
    pub fn crystallize(&self, name: &str, skill: &LearnedSkill) -> Result<PathBuf, String> {
        let slug = skill_slug(name).ok_or("Invalid skill name")?;
        fs::create_dir_all(self.dir()).map_err(|error| error.to_string())?;
        let path = self.dir().join(format!("{slug}.md"));
        let body = skill_markdown(&slug, skill);
        write_private(&path, &body).map_err(|error| error.to_string())?;
        Ok(path)
    }
}

fn yaml_safe(text: &str) -> String {
    text.replace(['\n', '\r'], " ")
        .replace('"', "'")
        .trim()
        .to_string()
}

fn numbered(steps: &[String]) -> String {
    if steps.is_empty() {
        return "1. (steps not recorded yet)\n".into();
    }
    steps
        .iter()
        .enumerate()
        .map(|(index, step)| format!("{}. {}\n", index + 1, yaml_safe(step)))
        .collect()
}

fn verification(text: &str) -> String {
    let text = text.trim();
    if text.is_empty() {
        "- Verify the result matches the goal before reporting done.\n".into()
    } else {
        format!("- {}\n", yaml_safe(text))
    }
}

fn pitfalls(items: &[String]) -> String {
    let lines: String = items
        .iter()
        .filter(|item| !item.trim().is_empty())
        .map(|item| format!("- {}\n", yaml_safe(item)))
        .collect();
    if lines.is_empty() {
        "- (none recorded yet)\n".into()
    } else {
        lines
    }
}
