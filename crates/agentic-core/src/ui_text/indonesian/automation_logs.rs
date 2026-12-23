use crate::ui_text::Entry;
use crate::ui_text::*;

pub const ENTRIES: &[Entry] = &[
    ("curator_archived_log", CURATOR_ARCHIVED_LOG),
    ("estop_on_log", ESTOP_ON_LOG),
    ("estop_off_log", ESTOP_OFF_LOG),
    ("estop_paused_log", ESTOP_PAUSED_LOG),
    ("estop_failed_log", ESTOP_FAILED_LOG),
    ("schedule_job_done_log", SCHEDULE_JOB_DONE_LOG),
    ("schedule_job_failed_log", SCHEDULE_JOB_FAILED_LOG),
    ("schedule_delivery_failed_log", SCHEDULE_DELIVERY_FAILED_LOG),
    ("schedule_no_executor_log", SCHEDULE_NO_EXECUTOR_LOG),
    ("schedule_skill_agent_log", SCHEDULE_SKILL_AGENT_LOG),
    ("schedule_skill_busy_log", SCHEDULE_SKILL_BUSY_LOG),
    ("delivery_panel_log", DELIVERY_PANEL_LOG),
    ("watch_op_log", WATCH_OP_LOG),
    ("watch_check_log", WATCH_CHECK_LOG),
    ("watch_check_failed_log", WATCH_CHECK_FAILED_LOG),
    ("watch_notify_title", WATCH_NOTIFY_TITLE),
    ("watch_notify_log", WATCH_NOTIFY_LOG),
];
