mod dynamic;
mod extra;
mod system;

pub use dynamic::{
    NEAR_LIMIT_STEPS, PromptContext, build_agent_system_prompt, build_runtime_note,
    build_stable_system_prompt, is_near_limit,
};
pub use extra::combined_extra;
pub use system::{
    CODING_ANIMATION_PROMPT, PYTHON_PROMPT, STANDARDS_PROMPT, SYSTEM_PROMPT, VERIFY_PROMPT,
    base_prompt,
};
