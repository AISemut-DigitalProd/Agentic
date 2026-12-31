use serde_json::Value;

use super::builtin_skills::SKILLS_UNAVAILABLE;
use super::completion::ActionOutcome;
use super::ports::{ActionExecutor, AgentUi, LlmPort};
use super::runtime::AgentRuntime;
use super::skill_provenance::tag_skill_file;
use crate::skills::{LearnedSkill, SKILL_PINNED, evolve_skill_file, patch_skill_file, skill_slug};
use crate::ui_text;
use crate::write_approval::SkillAuthor;

const NOTE_TARGET_CHARS: usize = 80;
const NOTE_LESSON_CHARS: usize = 120;

impl<E: ActionExecutor, L: LlmPort, U: AgentUi> AgentRuntime<E, L, U> {
    pub(super) fn learn_skill(&mut self, action: &Value) -> ActionOutcome {
        let name = text_arg(action, "name");
        let skill = LearnedSkill {
            description: text_arg(action, "description"),
            tags: list_arg(action, "tags"),
            steps: list_arg(action, "steps"),
            verification: action["verification"].as_str().unwrap_or_default().into(),
            pitfalls: list_arg(action, "pitfalls"),
        };
        if name.is_empty() || skill.description.is_empty() || skill.steps.is_empty() {
            return continue_with("learn_skill needs name, description, and at least one step.");
        }
        let Some(skills) = self.skills.clone() else {
            return continue_with(SKILLS_UNAVAILABLE);
        };
        if skill_slug(&name).is_some_and(|slug| skills.is_pinned(&slug)) {
            return continue_with(&pinned_message(&name));
        }
        match skills.crystallize(&name, &skill) {
            Ok(path) => {
                tag_skill_file(&path, SkillAuthor::AgentMade);
                let slug = path.file_stem().and_then(|s| s.to_str()).unwrap_or(&name);
                skills.record_revision(slug, "learned");
                self.state.skill_touched = true;
                self.ui.log(&ui_text::render(
                    ui_text::LEARN_SKILL_LOG,
                    &[("slug", slug), ("path", &path.display().to_string())],
                ));
                continue_with(&format!(
                    "Learned skill '{slug}' crystallized at {} with frontmatter, steps, verification, and pitfalls.",
                    path.display()
                ))
            }
            Err(error) => {
                self.ui.log(&ui_text::render(
                    ui_text::LEARN_SKILL_FAILED_LOG,
                    &[("name", &name), ("error", &error)],
                ));
                continue_with(&format!("Failed to crystallize skill '{name}': {error}"))
            }
        }
    }

    pub(super) fn evolve_skill(&mut self, action: &Value) -> ActionOutcome {
        let name = text_arg(action, "name");
        let lesson = text_arg(action, "lesson");
        let target = optional_arg(action, "target");
        let replacement = optional_arg(action, "replacement");
        let skills = self.skills.clone();
        if skills.as_ref().is_some_and(|s| s.is_pinned(&name)) {
            return continue_with(&pinned_message(&name));
        }
        let Some((skills, path)) = skills.and_then(|s| s.file_for(&name).map(|p| (s, p))) else {
            return continue_with(&format!(
                "evolve_skill: skill '{name}' was not found in AISemut_Agentic's skills_dir."
            ));
        };
        let out = match evolve_skill_file(&path, &lesson, target.as_deref(), replacement.as_deref())
        {
            Ok(out) => {
                let note: String = lesson.chars().take(NOTE_LESSON_CHARS).collect();
                skills.record_revision(&name, &format!("evolved: {note}"));
                self.state.skill_touched = true;
                self.ui.log(&ui_text::render(
                    ui_text::EVOLVE_SKILL_LOG,
                    &[("name", &name), ("out", &out)],
                ));
                out
            }
            Err(error) => {
                self.ui.log(&ui_text::render(
                    ui_text::EVOLVE_SKILL_FAILED_LOG,
                    &[("name", &name), ("error", &error)],
                ));
                format!("Failed to evolve skill '{name}': {error}")
            }
        };
        continue_with(&out)
    }

    pub(super) fn patch_skill(&mut self, action: &Value) -> ActionOutcome {
        let name = text_arg(action, "name");
        let target = action["target"].as_str().unwrap_or_default();
        let replacement = action["replacement"].as_str().unwrap_or_default();
        let skills = self.skills.clone();
        if skills.as_ref().is_some_and(|s| s.is_pinned(&name)) {
            return continue_with(&pinned_message(&name));
        }
        let Some((skills, path)) = skills.and_then(|s| s.file_for(&name).map(|p| (s, p))) else {
            return continue_with("Invalid skill name for patch_skill.");
        };
        let out = match patch_skill_file(&path, target, replacement) {
            Ok(out) => {
                let note: String = target.chars().take(NOTE_TARGET_CHARS).collect();
                skills.record_revision(&name, &format!("patched: {note}"));
                self.state.skill_touched = true;
                out
            }
            Err(error) => format!("Failed to patch skill: {error}"),
        };
        self.ui.log(&ui_text::render(
            ui_text::PATCH_SKILL_LOG,
            &[("name", &name), ("out", &out)],
        ));
        continue_with(&out)
    }

    pub(super) fn skill_stats(&mut self) -> ActionOutcome {
        self.ui.log(ui_text::SKILL_STATS_LOG);
        let out = self
            .skills
            .as_ref()
            .map(|skills| skills.format_stats())
            .unwrap_or_else(|| SKILLS_UNAVAILABLE.to_string());
        continue_with(&out)
    }
}

fn pinned_message(name: &str) -> String {
    format!("Skill '{name}' was left unchanged: {SKILL_PINNED}.")
}

fn continue_with(text: &str) -> ActionOutcome {
    ActionOutcome::Continue {
        observation: text.to_string(),
    }
}

fn text_arg(action: &Value, key: &str) -> String {
    action[key].as_str().unwrap_or_default().trim().to_string()
}

fn optional_arg(action: &Value, key: &str) -> Option<String> {
    Some(text_arg(action, key)).filter(|value| !value.is_empty())
}

fn list_arg(action: &Value, key: &str) -> Vec<String> {
    action[key]
        .as_array()
        .map(|items| {
            items
                .iter()
                .filter_map(Value::as_str)
                .map(|item| item.trim().to_string())
                .filter(|item| !item.is_empty())
                .collect()
        })
        .unwrap_or_default()
}
