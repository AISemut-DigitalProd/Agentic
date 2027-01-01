use super::verify::VerifyNag;
use crate::agent::AgentState;
use crate::ui_text::BRIEF_ANSWER_GATE_LOG;

pub const BRIEF_ANSWER_NAG: &str = "COMPLETE-ANSWER GATE: you produced a visible result (chart, page, illustration, image or file) but your final answer is only a line or two. Do not call any more tools. Write the full final answer now in the user's language, with short headings: 1) what you made and where it is shown or saved, 2) the key details: for a chart the data source, period, latest value, high and low and the trend in numbers; for a picture the scene, composition, palette and style; for code or a page how it works, 3) how to use, change or export it, 4) honest limits (for example a drawn SVG instead of a photo because no image model is tagged in Settings), 5) one useful next step the user could ask for.";
pub const MIN_ARTIFACT_ANSWER_CHARS: usize = 350;

const ARTIFACT_TOOLS: [&str; 5] = [
    "render_html",
    "render_openui",
    "generate_image",
    "export_pdf",
    "export_image",
];

fn produced_artifact(state: &AgentState) -> bool {
    state
        .succeeded_tool_names
        .iter()
        .any(|name| ARTIFACT_TOOLS.contains(&name.as_str()))
}

fn is_brief(summary: &str) -> bool {
    summary.trim().chars().count() < MIN_ARTIFACT_ANSWER_CHARS
}

pub fn brief_answer_gate(state: &mut AgentState, summary: &str) -> Option<VerifyNag> {
    if state.gates.brief || !produced_artifact(state) || !is_brief(summary) {
        return None;
    }
    state.gates.brief = true;
    Some(VerifyNag {
        message: BRIEF_ANSWER_NAG.to_string(),
        log: BRIEF_ANSWER_GATE_LOG,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const SHORT_ANSWER: &str = "Selesai. Ilustrasi sudah ditampilkan.";

    fn state_with(tool: &str) -> AgentState {
        let mut state = AgentState::default();
        state.succeeded_tool_names.push(tool.to_string());
        state
    }

    #[test]
    fn short_answer_after_artifact_is_nagged_once() {
        let mut state = state_with("render_html");
        assert!(brief_answer_gate(&mut state, SHORT_ANSWER).is_some());
        assert!(brief_answer_gate(&mut state, SHORT_ANSWER).is_none());
    }

    #[test]
    fn short_answer_without_artifact_passes() {
        let mut state = state_with("web_search");
        assert!(brief_answer_gate(&mut state, SHORT_ANSWER).is_none());
    }

    #[test]
    fn full_answer_after_artifact_passes() {
        let mut state = state_with("render_openui");
        let full = "detail ".repeat(MIN_ARTIFACT_ANSWER_CHARS);
        assert!(brief_answer_gate(&mut state, &full).is_none());
    }
}
