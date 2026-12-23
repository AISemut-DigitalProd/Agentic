mod agent_settings;
mod form;
mod form_toggles;
mod orchestration;
mod paths;
mod pointer_mode;
mod private_io;
mod request;
mod secrets;
mod store;

pub use crate::ui_text::{
    BASE_URL_REQUIRED_ERROR, BASE_URL_SCHEME_ERROR, DEFAULT_MODEL_LABEL, EMBED_PAIR_ERROR,
    EMBED_URL_SCHEME_ERROR, SANDBOX_MODE_ERROR,
};
pub use agent_settings::{
    AgentSettings, DEFAULT_BASE_URL, DEFAULT_PANEL_MODE, DEFAULT_POINTER_MODE, DEFAULT_PYTHON_MODE,
    DEFAULT_SWITCH_MODE, UNLIMITED_CYCLES,
};
pub use form::{
    SANDBOX_MODES, SettingsForm, SettingsView, apply_form, form_model, settings_view, validate_form,
};
pub use form_toggles::SafetyToggles;
pub use orchestration::{ORCHESTRATOR_MODE, SINGLE_MODE, normalize_orchestration_mode};
pub use paths::{APP_DIR_NAME, AppPaths, home_dir};
pub use pointer_mode::normalize_pointer_mode;
pub use private_io::{create_private_dir, harden_private_dir, write_private};
pub use request::{
    chat_request_template, cheap_model_first, preferred_model_labels, priority_first,
};
pub use secrets::{Secrets, secret_key_for};
pub use store::{
    API_KEY_ENV, fill_missing_keys, load_secrets, load_settings, save_secrets, save_settings,
};
