pub const WARNING_ERROR_LOG: &str = "⚠ {error}";
pub const PAGE_EVENT_LOG: &str = "🪟 {event}";
pub const MODELS_LOADING: &str = "AI models are still loading — try again in a moment.";
pub const SINGLE_MODEL_HINT: &str = "ℹ Hanya 1 model AI terdaftar — tambahkan model cadangan di Sistem → Model AI agar otomatis fallback saat 502/timeout.";
pub const OUTPUT_OPEN_FAILED: &str = "⚠ Could not open that output in a tab.";
pub const RESUME_WHILE_RUNNING: &str = "Stop the running agent before resuming another run.";
pub const SWITCH_WHILE_RUNNING: &str = "Stop the running agent before switching threads.";
pub const THREAD_NOT_FOUND: &str = "That conversation could not be loaded.";
pub const SETUP_SUPERSEDED: &str = "Pengaturan yang lebih baru sedang dimuat.";
pub const SETTINGS_BUSY_MESSAGE: &str =
    "Agen sedang berjalan. Hentikan dulu sebelum menyimpan pengaturan.";
pub const SETTINGS_INVALID_FORM_MESSAGE: &str = "Isi formulir tidak dapat dibaca.";
pub const SETTINGS_SAVED_RELOADING_MESSAGE: &str = "Tersimpan. Memuat ulang model…";
pub const SETTINGS_RELOADED_MESSAGE: &str = "Tersimpan. Model baru siap dipakai.";
pub const SETTINGS_RELOAD_FAILED_MESSAGE: &str = "Tersimpan, tetapi model gagal dimuat: {error}";
pub const SETTINGS_SAVE_FAILED_MESSAGE: &str = "Gagal menyimpan: {error}";
pub const SETTINGS_CONNECTED_MESSAGE: &str = "Terhubung ke {name}";
pub const CONNECTION_TOOLS_WORK: &str = "Tool calling works.";
pub const CONNECTION_TOOLS_MISSING: &str =
    "This model did not call a tool, so the agent will use the slower JSON action mode.";
pub const SETTINGS_TEST_FAILED_MESSAGE: &str = "Gagal: {error}";
pub const SETTINGS_TEST_HINTED_MESSAGE: &str = "Failed: {hint} Detail: {error}";
pub const CONNECTION_QUOTA_HINT: &str = "Quota or credits at the provider are used up.";
pub const CONNECTION_RATE_LIMIT_HINT: &str =
    "The provider is limiting requests. Try again in a moment.";
pub const CONNECTION_AUTH_HINT: &str = "The API key was rejected or the model id does not exist.";
pub const APPROVAL_RULE_REMOVED: &str = "Agent will ask every time for this permission.";
pub const APPROVALS_RESET: &str = "All saved permissions were reset.";
pub const APPROVALS_RESET_FAILED: &str = "Could not reset saved permissions. Try again.";
pub const APPROVAL_REMOVE_FAILED: &str = "Could not remove this permission. Try again.";
