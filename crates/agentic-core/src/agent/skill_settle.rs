use super::ports::{ActionExecutor, AgentUi, LlmPort};
use super::run_steps::is_procedural_run;
use super::runtime::AgentRuntime;
use crate::guard::unrecovered_failures;
use crate::skills::{LearnedSkill, skill_markdown, skill_slug};
use crate::ui_text::{self, SKILL_CREATE_FAILED_LOG, SKILL_CREATED_LOG, SKILL_DRAFT_LOG};

const RECOVERY_NOTE_STEP: u32 = 4;
const SELF_LEARN_STEP: u32 = 6;
const SUMMARY_CHARS: usize = 120;
const TASK_CHARS: usize = 160;
const FALLBACK_SLUG: &str = "sesi-agent";

impl<E: ActionExecutor, L: LlmPort, U: AgentUi> AgentRuntime<E, L, U> {
    pub(super) fn settle_skills(&mut self, ok: bool) {
        let names = std::mem::take(&mut self.state.active_skills);
        let Some(skills) = self.skills.clone() else {
            return;
        };
        let recovered = !self.state.failed_actions.is_empty() || self.state.python_retries > 0;
        let step = self.state.step;
        for name in &names {
            skills.record_outcome(name, ok);
            if !ok {
                let summary: String = self
                    .state
                    .last_summary
                    .chars()
                    .take(SUMMARY_CHARS)
                    .collect();
                let lesson = format!("Run stopped at step {step} before completion ({summary})");
                skills.record_failure_lesson(name, &lesson);
            } else if step >= RECOVERY_NOTE_STEP && recovered {
                let note = format!(
                    "Succeeded after recovery at step {step}; re-check the earlier failing step before retrying it."
                );
                skills.record_note(name, &note);
            }
        }
        let worth_learning = is_procedural_run(&self.state.run_steps) && self.finished_cleanly();
        if ok && worth_learning && step >= SELF_LEARN_STEP && !self.state.skill_touched {
            self.draft_learned_skill();
        }
    }

    fn finished_cleanly(&self) -> bool {
        self.state.denied_actions.is_empty() && unrecovered_failures(&self.state).is_empty()
    }

    fn draft_learned_skill(&mut self) {
        let task = self.state.task.trim().to_string();
        let slug = skill_slug(&task).unwrap_or_else(|| FALLBACK_SLUG.to_string());
        let draft = LearnedSkill {
            description: format!(
                "Reusable procedure from a completed run: {}",
                task.chars().take(TASK_CHARS).collect::<String>()
            ),
            steps: self
                .state
                .run_steps
                .iter()
                .map(|step| step.line.clone())
                .collect(),
            verification: "Confirm the same end state before calling done.".into(),
            ..LearnedSkill::default()
        };
        let preview = skill_markdown(&slug, &draft);
        self.ui
            .log(&ui_text::render(SKILL_DRAFT_LOG, &[("slug", &slug)]));
        match self.save_skill(&slug, &preview) {
            Ok(path) => self
                .ui
                .log(&ui_text::render(SKILL_CREATED_LOG, &[("path", &path)])),
            Err(error) => self.ui.log(&ui_text::render(
                SKILL_CREATE_FAILED_LOG,
                &[("error", &error)],
            )),
        }
    }
}
