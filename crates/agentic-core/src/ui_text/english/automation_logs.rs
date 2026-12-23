use crate::ui_text::Entry;

pub const ENTRIES: &[Entry] = &[
    (
        "curator_archived_log",
        "🗂 Curator archived {count} unused agent-made skills.",
    ),
    (
        "estop_on_log",
        "🛑 Emergency stop engaged — schedules and background work stopped.",
    ),
    (
        "estop_off_log",
        "✅ Emergency stop released — schedules resume.",
    ),
    (
        "estop_paused_log",
        "🛑 Emergency stop engaged — {component} held until released.",
    ),
    (
        "estop_failed_log",
        "✕ Emergency stop change failed: {error}",
    ),
    ("schedule_job_done_log", "✓ Scheduled job [{id}] finished."),
    (
        "schedule_job_failed_log",
        "✕ Scheduled job [{id}] failed: {error}",
    ),
    (
        "schedule_delivery_failed_log",
        "✕ Delivering the result of schedule [{id}] failed: {error}",
    ),
    (
        "schedule_no_executor_log",
        "✕ Schedule [{id}] skipped: no job executor configured.",
    ),
    (
        "schedule_skill_agent_log",
        "↪ Schedule [{id}] is running skill '{name}' through the agent.",
    ),
    (
        "schedule_skill_busy_log",
        "⏸ Schedule [{id}] for skill '{name}' skipped because the agent is busy.",
    ),
    (
        "delivery_panel_log",
        "📨 Schedule result ({platform}): {text}",
    ),
    ("watch_op_log", "👁 watch_page({op})"),
    ("watch_check_log", "👁 Watch [{id}] checked: {value}"),
    (
        "watch_check_failed_log",
        "✕ Watch [{id}] check failed: {error}",
    ),
    ("watch_notify_title", "Page watch triggered"),
    ("watch_notify_log", "🔔 {title}: {body}"),
];
