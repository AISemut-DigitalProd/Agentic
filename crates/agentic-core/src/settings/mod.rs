mod agent_settings;
mod orchestration;
mod paths;
mod pointer_mode;
mod request;
mod secrets;
mod store;

pub use agent_settings::{
    AgentSettings, DEFAULT_BASE_URL, DEFAULT_MODEL_LABEL, DEFAULT_PANEL_MODE, DEFAULT_POINTER_MODE,
    DEFAULT_PYTHON_MODE, DEFAULT_SWITCH_MODE, UNLIMITED_CYCLES,
};
pub use orchestration::{ORCHESTRATOR_MODE, SINGLE_MODE, normalize_orchestration_mode};
pub use paths::{APP_DIR_NAME, AppPaths, home_dir};
pub use pointer_mode::normalize_pointer_mode;
pub use request::chat_request_template;
pub use secrets::{Secrets, secret_key_for};
pub(crate) use store::write_private;
pub use store::{
    API_KEY_ENV, fill_missing_keys, load_secrets, load_settings, save_secrets, save_settings,
};
