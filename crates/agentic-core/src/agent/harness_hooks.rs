use std::path::PathBuf;

use super::ports::{ActionExecutor, AgentUi, LlmPort};
use super::runtime::AgentRuntime;
use crate::harness::{
    JudgeVerdict, OVERLAY_LIMIT, PreflightReport, format_preflight, format_selected_overlays,
    judge_deliverable, load_library_at, record_lesson_at, reflect_contrast, select_overlays,
};
use crate::ui_text::{self, HARNESS_REFLECTOR_LOG, HARNESS_SELF_JUDGE_LOG};

pub const FAILURE_TRACE_CHARS: usize = 200;
const SECTION_GAP: &str = "\n\n";
const BROKEN_RENDER_TRACE: &str = "the rendered card is broken (the self-judge found a defect)";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HarnessSetup {
    pub library: PathBuf,
    pub preflight: PreflightReport,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ToolTrace {
    Succeeded(String),
    Failed(String, String),
}

impl<E: ActionExecutor, L: LlmPort, U: AgentUi> AgentRuntime<E, L, U> {
    pub fn with_harness(mut self, setup: HarnessSetup) -> Self {
        self.harness = Some(setup);
        self
    }

    pub(super) fn note_trace(&mut self, trace: ToolTrace) {
        match trace {
            ToolTrace::Succeeded(name) => self.note_tool_success(&name),
            ToolTrace::Failed(name, error) => self.note_tool_failure(&name, &error),
        }
    }

    pub(super) fn note_tool_success(&mut self, name: &str) {
        let names = &mut self.state.succeeded_tool_names;
        if !names.iter().any(|known| known == name) {
            names.push(name.to_string());
        }
    }

    pub(super) fn note_render_result(&mut self, name: &str, broken: bool) {
        self.state.verified = !broken;
        if !broken {
            return self.note_tool_success(name);
        }
        self.state
            .succeeded_tool_names
            .retain(|known| known != name);
        self.note_tool_failure(name, BROKEN_RENDER_TRACE);
    }

    pub(super) fn note_tool_failure(&mut self, name: &str, error: &str) {
        self.state.tool_loop.mark_failed();
        let summary: String = error.trim().chars().take(FAILURE_TRACE_CHARS).collect();
        self.state
            .failed_tool_traces
            .push((name.to_string(), summary));
    }

    pub(super) fn harness_block(&self, task: &str) -> String {
        let Some(setup) = self.harness.as_ref() else {
            return String::new();
        };
        let preflight = format_preflight(&self.live_preflight(&setup.preflight));
        let library = load_library_at(&setup.library);
        let overlays = format_selected_overlays(&select_overlays(&library, task, OVERLAY_LIMIT));
        if overlays.is_empty() {
            return preflight;
        }
        format!("{preflight}{SECTION_GAP}{overlays}")
    }

    fn live_preflight(&self, base: &PreflightReport) -> PreflightReport {
        let mcp_servers_count = self
            .mcp
            .as_ref()
            .map(|runner| runner.hub.enabled_summary().len())
            .unwrap_or(base.mcp_servers_count);
        let skills_count = self
            .skills
            .as_ref()
            .map(|skills| skills.entries().len())
            .unwrap_or(base.skills_count);
        PreflightReport {
            mcp_servers_count,
            skills_count,
            ..base.clone()
        }
    }

    pub(super) fn reflect_on_done(&mut self) {
        let Some(setup) = self.harness.as_ref() else {
            return;
        };
        let before = load_library_at(&setup.library).lessons.len();
        let reflections = reflect_contrast(
            &self.state.failed_tool_traces,
            &self.state.succeeded_tool_names,
            &self.state.task,
        );
        for reflection in &reflections {
            record_lesson_at(&setup.library, reflection, true);
        }
        let saved = load_library_at(&setup.library)
            .lessons
            .len()
            .saturating_sub(before);
        if saved > 0 {
            self.ui.log(&ui_text::render(
                HARNESS_REFLECTOR_LOG,
                &[("saved", &saved.to_string())],
            ));
        }
    }

    pub(super) fn self_judge(&self, kind: &str, html: &str) -> JudgeVerdict {
        let verdict = judge_deliverable(kind, html);
        if !verdict.ok {
            let issues = verdict.issues.join("; ");
            self.ui.log(&ui_text::render(
                HARNESS_SELF_JUDGE_LOG,
                &[("issues", &issues)],
            ));
        }
        verdict
    }
}
