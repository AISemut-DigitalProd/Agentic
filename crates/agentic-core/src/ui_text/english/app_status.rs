use crate::ui_text::Entry;
use crate::ui_text::*;

pub const ENTRIES: &[Entry] = &[
    ("warning_error_log", WARNING_ERROR_LOG),
    ("page_event_log", PAGE_EVENT_LOG),
    ("models_loading", MODELS_LOADING),
    ("single_model_hint", SINGLE_MODEL_HINT),
    ("output_open_failed", OUTPUT_OPEN_FAILED),
    ("resume_while_running", RESUME_WHILE_RUNNING),
    ("switch_while_running", SWITCH_WHILE_RUNNING),
    ("thread_not_found", THREAD_NOT_FOUND),
    ("setup_superseded", SETUP_SUPERSEDED),
    ("settings_busy_message", SETTINGS_BUSY_MESSAGE),
    (
        "settings_invalid_form_message",
        SETTINGS_INVALID_FORM_MESSAGE,
    ),
    (
        "settings_saved_reloading_message",
        SETTINGS_SAVED_RELOADING_MESSAGE,
    ),
    ("settings_reloaded_message", SETTINGS_RELOADED_MESSAGE),
    (
        "settings_reload_failed_message",
        SETTINGS_RELOAD_FAILED_MESSAGE,
    ),
    ("settings_save_failed_message", SETTINGS_SAVE_FAILED_MESSAGE),
    ("settings_connected_message", SETTINGS_CONNECTED_MESSAGE),
    ("connection_tools_work", CONNECTION_TOOLS_WORK),
    ("connection_tools_missing", CONNECTION_TOOLS_MISSING),
    ("settings_test_failed_message", SETTINGS_TEST_FAILED_MESSAGE),
    ("settings_test_hinted_message", SETTINGS_TEST_HINTED_MESSAGE),
    ("connection_quota_hint", CONNECTION_QUOTA_HINT),
    ("connection_rate_limit_hint", CONNECTION_RATE_LIMIT_HINT),
    ("connection_auth_hint", CONNECTION_AUTH_HINT),
    ("approval_rule_removed", APPROVAL_RULE_REMOVED),
    ("approvals_reset", APPROVALS_RESET),
    ("approvals_reset_failed", APPROVALS_RESET_FAILED),
    ("approval_remove_failed", APPROVAL_REMOVE_FAILED),
];
