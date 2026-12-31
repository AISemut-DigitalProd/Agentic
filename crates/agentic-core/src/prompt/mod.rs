mod dynamic;
mod extra;
mod headless;
mod local_time;
mod model_guide;
mod system;

pub use dynamic::{
    NEAR_LIMIT_STEPS, PromptContext, build_agent_system_prompt, build_runtime_note,
    build_stable_system_prompt, is_near_limit,
};
pub use extra::combined_extra;
pub use headless::{HEADLESS_PROMPT, headless_prompt_for_model};
pub use local_time::{format_local_date_time, local_date_time};
pub use model_guide::model_guide;
pub use system::{
    CODING_ANIMATION_PROMPT, PYTHON_PROMPT, STANDARDS_PROMPT, SYSTEM_PROMPT, VERIFY_PROMPT,
    base_prompt, base_prompt_for_model, base_prompt_for_models, primary_model_id,
};
