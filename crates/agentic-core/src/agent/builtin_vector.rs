use serde_json::Value;

use super::completion::ActionOutcome;
use super::ports::{ActionExecutor, AgentUi, LlmPort};
use super::runtime::AgentRuntime;
use crate::agent::FILES_UNAVAILABLE;
use crate::ui_text;
use crate::vector::{detect_vector_clis, doctor_report, optimize_svg};

const OPTIMIZE_OP: &str = "optimize_svg";
const DOCTOR_OP: &str = "doctor";
const DEFAULT_SVG_NAME: &str = "optimized-svg";

impl<E: ActionExecutor, L: LlmPort, U: AgentUi> AgentRuntime<E, L, U> {
    pub(super) fn vector_tools(&mut self, action: &Value) -> ActionOutcome {
        let implied = action["svg"].as_str().map(|_| OPTIMIZE_OP);
        let op = action["op"].as_str().or(implied).unwrap_or(DOCTOR_OP);
        let observation = match op {
            OPTIMIZE_OP => self.optimize_svg_action(action),
            _ => doctor_report(&detect_vector_clis()),
        };
        self.ui
            .log(&ui_text::render(ui_text::VECTOR_TOOLS_LOG, &[("op", op)]));
        ActionOutcome::Continue { observation }
    }

    fn optimize_svg_action(&self, action: &Value) -> String {
        let svg = action["svg"].as_str().unwrap_or_default();
        let optimized = match optimize_svg(svg) {
            Ok(optimized) => optimized,
            Err(error) => return format!("vector_tools optimize_svg error: {error}"),
        };
        let name = match action["name"].as_str().map(str::trim) {
            Some(name) if !name.is_empty() => name,
            _ => DEFAULT_SVG_NAME,
        };
        let sizes = format!(
            "{} -> {} bytes",
            optimized.original_bytes, optimized.optimized_bytes
        );
        let saved = match self.files.as_ref() {
            Some(files) => files.write_file(&format!("{name}.svg"), &optimized.svg),
            None => Err(FILES_UNAVAILABLE.to_string()),
        };
        match saved {
            Ok(saved) => format!("vector_tools optimize_svg: {sizes} ({saved})."),
            Err(error) => format!(
                "vector_tools optimize_svg: {sizes}, but saving failed: {error}\n{}",
                optimized.svg
            ),
        }
    }
}
