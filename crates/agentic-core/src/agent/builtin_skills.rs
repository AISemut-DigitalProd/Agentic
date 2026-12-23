use std::fs;

use serde_json::Value;

use super::completion::ActionOutcome;
use super::ports::{ActionExecutor, AgentUi, LlmPort};
use super::runtime::AgentRuntime;
use crate::safety::append_threat_warning;
use crate::skills::{SKILL_LABEL, SkillEntry, fence_skill};
use crate::ui_text;

pub const SKILLS_UNAVAILABLE: &str = "Skill library is not configured.";
pub const LIST_LIMIT: usize = 60;
pub const SEARCH_LIMIT: usize = 15;

impl<E: ActionExecutor, L: LlmPort, U: AgentUi> AgentRuntime<E, L, U> {
    pub(super) fn list_skills(&mut self) -> ActionOutcome {
        let entries = self.skill_entries();
        let summary: Vec<String> = entries
            .iter()
            .take(LIST_LIMIT)
            .map(|entry| format!("{} [{}]", entry.name, entry.source))
            .collect();
        let message = if entries.is_empty() {
            "none yet".to_string()
        } else if entries.len() > LIST_LIMIT {
            format!(
                "{} (+{} more, use search_skills to filter)",
                summary.join(", "),
                entries.len() - LIST_LIMIT
            )
        } else {
            summary.join(", ")
        };
        self.ui.log(&ui_text::render(
            ui_text::SKILLS_FOUND_LOG,
            &[("count", &entries.len().to_string())],
        ));
        ActionOutcome::Continue {
            observation: format!("Installed skill list ({} total): {message}", entries.len()),
        }
    }

    pub(super) fn search_skills(&mut self, action: &Value) -> ActionOutcome {
        let query = action["query"]
            .as_str()
            .unwrap_or_default()
            .trim()
            .to_ascii_lowercase();
        let hits = self
            .skills
            .as_ref()
            .map(|skills| skills.search(&query, SEARCH_LIMIT))
            .unwrap_or_default();
        self.ui.log(&ui_text::render(
            ui_text::SEARCH_SKILLS_LOG,
            &[("query", &query), ("count", &hits.len().to_string())],
        ));
        let body = if hits.is_empty() {
            "not found".to_string()
        } else {
            hits.join("\n")
        };
        ActionOutcome::Continue {
            observation: format!("Skill search results for “{query}”:\n{body}"),
        }
    }

    pub(super) fn use_skill(&mut self, action: &Value) -> ActionOutcome {
        let name = action["name"]
            .as_str()
            .unwrap_or_default()
            .trim()
            .to_string();
        let found = self.skills.as_ref().and_then(|skills| skills.find(&name));
        let loaded = found.and_then(|entry| {
            fs::read_to_string(&entry.path)
                .ok()
                .map(|body| (entry, body))
        });
        let Some((entry, body)) = loaded else {
            self.ui.log(&ui_text::render(
                ui_text::SKILL_NOT_FOUND_LOG,
                &[("name", &name)],
            ));
            return ActionOutcome::Continue {
                observation: format!(
                    "Skill '{name}' is unavailable. Use search_skills to find an installed skill."
                ),
            };
        };
        self.activate_skill(&entry);
        ActionOutcome::Continue {
            observation: self.skill_observation(&entry, &body),
        }
    }

    fn activate_skill(&mut self, entry: &SkillEntry) {
        if let Some(skills) = self.skills.as_ref() {
            skills.record_use(&entry.name);
        }
        self.record_skill_use(&entry.name);
        let active = &mut self.state.active_skills;
        if !active
            .iter()
            .any(|name| name.eq_ignore_ascii_case(&entry.name))
        {
            active.push(entry.name.clone());
        }
        self.ui.log(&ui_text::render(
            ui_text::SKILL_USE_LOG,
            &[("name", &entry.name), ("source", &entry.source)],
        ));
    }

    fn skill_observation(&self, entry: &SkillEntry, body: &str) -> String {
        let mut content = fence_skill(&entry.name, &entry.source, body);
        let findings = append_threat_warning(&mut content, SKILL_LABEL);
        if !findings.is_empty() {
            self.ui.log(&ui_text::render(
                ui_text::SKILL_THREAT_LOG,
                &[("name", &entry.name), ("findings", &findings.join(", "))],
            ));
        }
        let pitfalls = self
            .skills
            .as_ref()
            .and_then(|skills| skills.pitfalls_summary(&entry.name));
        if let Some(pitfalls) = pitfalls {
            content.push_str("\n\n");
            content.push_str(&pitfalls);
        }
        content
    }

    fn skill_entries(&self) -> Vec<SkillEntry> {
        self.skills
            .as_ref()
            .map(|skills| skills.entries())
            .unwrap_or_default()
    }
}
