pub const SYSTEM_PROMPT: &str = include_str!("../../assets/prompts/system.md");
pub const PYTHON_PROMPT: &str = include_str!("../../assets/prompts/python.md");
pub const VERIFY_PROMPT: &str = include_str!("../../assets/prompts/verify.md");
pub const CODING_ANIMATION_PROMPT: &str = include_str!("../../assets/prompts/coding_animation.md");
pub const STANDARDS_PROMPT: &str = include_str!("../../assets/prompts/standards.md");

const SECTION_GAP: &str = "\n\n";

pub fn base_prompt() -> String {
    [
        SYSTEM_PROMPT,
        PYTHON_PROMPT,
        VERIFY_PROMPT,
        CODING_ANIMATION_PROMPT,
        STANDARDS_PROMPT,
    ]
    .join(SECTION_GAP)
}
