use crate::ui_text::Entry;
use crate::ui_text::*;

pub const ENTRIES: &[Entry] = &[
    ("base_url_required_error", BASE_URL_REQUIRED_ERROR),
    ("base_url_scheme_error", BASE_URL_SCHEME_ERROR),
    ("embed_url_scheme_error", EMBED_URL_SCHEME_ERROR),
    ("embed_pair_error", EMBED_PAIR_ERROR),
    ("sandbox_mode_error", SANDBOX_MODE_ERROR),
    ("whisper_model_error", WHISPER_MODEL_ERROR),
    ("default_model_label", DEFAULT_MODEL_LABEL),
    ("model_not_configured_error", MODEL_NOT_CONFIGURED_ERROR),
    ("no_models_error", NO_MODELS_ERROR),
    ("connection_timeout_error", CONNECTION_TIMEOUT_ERROR),
    ("model_name_required_error", MODEL_NAME_REQUIRED_ERROR),
    ("model_label_taken_error", MODEL_LABEL_TAKEN_ERROR),
    ("model_entry_missing_error", MODEL_ENTRY_MISSING_ERROR),
];
