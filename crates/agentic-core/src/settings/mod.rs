mod agent_settings;
mod extra_keys;
mod form;
mod form_checks;
mod form_toggles;
mod form_voice;
mod llm_options;
mod locale_setting;
mod model_entry;
mod model_roster;
mod orchestration;
mod paths;
mod paths_llm;
mod paths_trust;
mod pointer_mode;
mod private_io;
mod probe_model;
mod request;
mod secrets;
mod store;

pub use crate::ui_text::{
    BASE_URL_REQUIRED_ERROR, BASE_URL_SCHEME_ERROR, DEFAULT_MODEL_LABEL, EMBED_PAIR_ERROR,
    EMBED_URL_SCHEME_ERROR, SANDBOX_MODE_ERROR, WHISPER_MODEL_ERROR,
};
pub use agent_settings::{
    AgentSettings, DEFAULT_BASE_URL, DEFAULT_MAX_CYCLES, DEFAULT_PANEL_MODE, DEFAULT_POINTER_MODE,
    DEFAULT_PYTHON_MODE, DEFAULT_SWITCH_MODE,
};
pub use extra_keys::{
    add_extra_keys, extra_key_references, rekey_extra_keys, remove_extra_key, replace_extra_keys,
};
pub use form::{
    SANDBOX_MODES, SettingsForm, SettingsView, apply_form, settings_view, validate_form,
};
pub use form_toggles::SafetyToggles;
pub use form_voice::VoiceForm;
pub use llm_options::{LlmOptionsForm, LlmOptionsView, saving_policy};
pub use locale_setting::{
    DEFAULT_LOCALE_CODE, apply_saved_locale, effective_locale, locale_codes, normalize_locale_code,
    saved_locale,
};
pub use model_entry::{ModelEntryForm, ModelRow, roster_rows};
pub use model_roster::{
    entry_probe, promote_entry, remove_entry, save_entry, stored_entry, validate_entry,
};
pub use orchestration::{ORCHESTRATOR_MODE, SINGLE_MODE, normalize_orchestration_mode};
pub use paths::{APP_DIR_NAME, AppPaths, home_dir};
pub use pointer_mode::normalize_pointer_mode;
pub use private_io::{create_private_dir, harden_private_dir, write_private};
pub use probe_model::probe_model;
pub use request::{
    chat_request_template, cheap_model_first, preferred_model_labels, priority_first,
};
pub use secrets::{Secrets, secret_key_for};
pub use store::{
    API_KEY_ENV, fill_missing_keys, load_secrets, load_settings, save_secrets, save_settings,
    secrets_in_plaintext,
};
