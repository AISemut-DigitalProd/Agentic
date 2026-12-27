use crate::ui_text::Entry;
use crate::ui_text::*;

pub const ENTRIES: &[Entry] = &[
    ("running_status", RUNNING_STATUS),
    ("unlimited_steps", UNLIMITED_STEPS),
    ("done_status", DONE_STATUS),
    ("stopped_status", STOPPED_STATUS),
    ("paused_status", PAUSED_STATUS),
    ("paused_model_error_status", PAUSED_MODEL_ERROR_STATUS),
    ("paused_blocked_status", PAUSED_BLOCKED_STATUS),
    ("retry_budget_stop_status", RETRY_BUDGET_STOP_STATUS),
    ("sources_blocked_stop_status", SOURCES_BLOCKED_STOP_STATUS),
    ("step_limit_status", STEP_LIMIT_STATUS),
    ("python_limit_status", PYTHON_LIMIT_STATUS),
    ("tool_loop_halt_status", TOOL_LOOP_HALT_STATUS),
    ("cycle_limit_status", CYCLE_LIMIT_STATUS),
    ("auto_continue_off_status", AUTO_CONTINUE_OFF_STATUS),
    ("waiting_permission_status", WAITING_PERMISSION_STATUS),
    ("waiting_reply_status", WAITING_REPLY_STATUS),
    ("oauth_wait_status", OAUTH_WAIT_STATUS),
    ("empty_budget_stop_status", EMPTY_BUDGET_STOP_STATUS),
    ("empty_no_fallback_status", EMPTY_NO_FALLBACK_STATUS),
    ("status_job_step", STATUS_JOB_STEP),
    ("status_step", STATUS_STEP),
    ("status_job_running", STATUS_JOB_RUNNING),
    ("status_handoff_notice", STATUS_HANDOFF_NOTICE),
    ("stream_step_notice", STREAM_STEP_NOTICE),
];
