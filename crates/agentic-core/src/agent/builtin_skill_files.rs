use serde_json::Value;

use super::builtin_skills::SKILLS_UNAVAILABLE;
use super::completion::ActionOutcome;
use super::ports::{ActionExecutor, AgentUi, LlmPort};
use super::runtime::AgentRuntime;
use super::skill_provenance::tag_skill_file;
use crate::ui_text;
use crate::write_approval::author_for;

impl<E: ActionExecutor, L: LlmPort, U: AgentUi> AgentRuntime<E, L, U> {
    pub(super) fn create_skill(&mut self, action: &Value) -> ActionOutcome {
        let name = action["name"].as_str().unwrap_or_default().to_string();
        let body = action["content"]
            .as_str()
            .or_else(|| action["body"].as_str())
            .unwrap_or_default();
        let observation = match self.save_skill(&name, body) {
            Ok(path) => {
                self.state.skill_touched = true;
                self.ui.log(&ui_text::render(
                    ui_text::SKILL_FILE_CREATED_LOG,
                    &[("name", &name), ("path", &path)],
                ));
                format!("Skill '{name}' saved to {path}.")
            }
            Err(error) => {
                self.ui.log(&ui_text::render(
                    ui_text::SKILL_FILE_CREATE_FAILED_LOG,
                    &[("name", &name), ("error", &error)],
                ));
                format!("Failed to create skill '{name}': {error}")
            }
        };
        ActionOutcome::Continue { observation }
    }

    pub(super) fn delete_skill(&mut self, action: &Value) -> ActionOutcome {
        let name = action["name"].as_str().unwrap_or_default();
        let result = match self.skills.as_ref() {
            Some(skills) => skills.delete(name),
            None => Err(SKILLS_UNAVAILABLE.to_string()),
        };
        let observation = match result {
            Ok(()) => {
                self.ui.log(&ui_text::render(
                    ui_text::SKILL_DELETED_LOG,
                    &[("name", name)],
                ));
                format!("Skill '{name}' deleted.")
            }
            Err(error) => {
                self.ui.log(&ui_text::render(
                    ui_text::SKILL_DELETE_FAILED_LOG,
                    &[("name", name), ("error", &error)],
                ));
                format!("Failed to delete skill '{name}': {error}")
            }
        };
        ActionOutcome::Continue { observation }
    }

    pub(super) fn draft_skill(&mut self, action: &Value) -> ActionOutcome {
        let name = action["name"].as_str().unwrap_or_default().trim();
        let content = action["content"].as_str().unwrap_or_default();
        if name.is_empty() || content.trim().is_empty() {
            return ActionOutcome::Continue {
                observation: "draft_skill needs name and content.".into(),
            };
        }
        self.state.skill_draft = Some((name.to_string(), content.to_string()));
        ActionOutcome::Continue {
            observation: format!(
                "Skill draft '{name}' stored in memory. Test it now; then call commit_skill to save."
            ),
        }
    }

    pub(super) fn commit_skill(&mut self) -> ActionOutcome {
        let Some((name, body)) = self.state.skill_draft.take() else {
            return ActionOutcome::Continue {
                observation: "No skill draft to commit.".into(),
            };
        };
        let observation = match self.save_skill(&name, &body) {
            Ok(path) => {
                self.ui.log(&ui_text::render(
                    ui_text::SKILL_COMMITTED_LOG,
                    &[("path", &path)],
                ));
                format!("Skill '{name}' saved to {path}.")
            }
            Err(error) => format!("Failed to save skill: {error}"),
        };
        ActionOutcome::Continue { observation }
    }

    pub(super) fn save_skill(&self, name: &str, body: &str) -> Result<String, String> {
        let skills = self.skills.as_ref().ok_or(SKILLS_UNAVAILABLE)?;
        let path = skills.create(name, body)?;
        tag_skill_file(&path, author_for(self.safeguards.origin()));
        Ok(path.to_string_lossy().into_owned())
    }
}
