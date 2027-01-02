pub const RUNNING_STATUS: &str = "Running";
pub const UNLIMITED_STEPS: &str = "∞";
pub const DONE_STATUS: &str = "Done";
pub const STOPPED_STATUS: &str = "Stopped";
pub const PAUSED_STATUS: &str = "Paused";
pub const PAUSED_MODEL_ERROR_STATUS: &str = "Paused (model error)";
pub const PAUSED_BLOCKED_STATUS: &str = "Paused (blocked)";
pub const RETRY_BUDGET_STOP_STATUS: &str = "Stopped (retry budget ran out)";
pub const SOURCES_BLOCKED_STOP_STATUS: &str = "Stopped (every source refused access)";
pub const STEP_LIMIT_STATUS: &str = "Paused (step limit)";
pub const TOKEN_BUDGET_STATUS: &str = "Paused (token budget)";
pub const PYTHON_LIMIT_STATUS: &str = "Paused (Python retry limit)";
pub const TOOL_LOOP_HALT_STATUS: &str = "Paused (tool loop)";
pub const CYCLE_LIMIT_STATUS: &str = "Paused (cycle limit)";
pub const AUTO_CONTINUE_OFF_STATUS: &str = "Paused (auto-continue off)";
pub const WAITING_PERMISSION_STATUS: &str = "Waiting for permission";
pub const WAITING_REPLY_STATUS: &str = "Waiting for your reply";
pub const OAUTH_WAIT_STATUS: &str = "Waiting for MCP OAuth";
pub const EMPTY_BUDGET_STOP_STATUS: &str =
    "Stopped: model kept returning empty replies and retry budget ran out";
pub const EMPTY_NO_FALLBACK_STATUS: &str =
    "Stopped: model returned an empty reply and no fallback model is available";
pub const STATUS_JOB_STEP: &str = "Job #{cycle} · Step {step}/{total}";
pub const STATUS_STEP: &str = "Step {step}/{total}";
pub const STATUS_JOB_RUNNING: &str = "Job #{cycle} · Running";
pub const STATUS_HANDOFF_NOTICE: &str = "Auto-Continuing… Job #{cycle} ({reason})";
pub const STREAM_STEP_NOTICE: &str = "Step {step} — Inspecting page & planning…";
