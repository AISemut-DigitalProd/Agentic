pub const SYSTEM_PROMPT: &str = include_str!("../../assets/prompts/system.md");
pub const PYTHON_PROMPT: &str = include_str!("../../assets/prompts/python.md");
pub const VERIFY_PROMPT: &str = include_str!("../../assets/prompts/verify.md");
pub const CODING_ANIMATION_PROMPT: &str = include_str!("../../assets/prompts/coding_animation.md");
pub const STANDARDS_PROMPT: &str = include_str!("../../assets/prompts/standards.md");

use super::model_guide::model_guide;
use crate::llm::ModelSpec;

pub(super) const SECTION_GAP: &str = "\n\n";

pub fn base_prompt() -> String {
    base_prompt_for_model("")
}

pub fn base_prompt_for_models(models: &[ModelSpec]) -> String {
    base_prompt_for_model(primary_model_id(models))
}

pub fn primary_model_id(models: &[ModelSpec]) -> &str {
    models
        .iter()
        .find(|model| model.is_configured())
        .map_or("", |model| model.model.as_str())
}

pub fn base_prompt_for_model(model_id: &str) -> String {
    prompt_sections(model_id).join(SECTION_GAP)
}

pub(super) fn prompt_sections(model_id: &str) -> [&'static str; 6] {
    [
        SYSTEM_PROMPT,
        PYTHON_PROMPT,
        VERIFY_PROMPT,
        CODING_ANIMATION_PROMPT,
        STANDARDS_PROMPT,
        model_guide(model_id),
    ]
}

#[cfg(test)]
#[path = "system_tests.rs"]
mod tests;
