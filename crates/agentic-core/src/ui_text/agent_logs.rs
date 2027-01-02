pub const STEP_LIMIT_LOG: &str = "⏸ Step soft limit reached — click Resume to continue.";
pub const TOKEN_BUDGET_LOG: &str = "⏸ This run used {used} tokens, over its {limit}-token budget — click Resume to allow another budget.";
pub const AUTO_CONTINUE_OFF_LOG: &str =
    "⏸ Auto-Continuation is disabled in Settings — click Resume to continue.";
pub const PAUSED_LOG: &str = "⏸ Paused by user — click Resume to continue.";
pub const RESUMED_LOG: &str = "▶ Resuming agent…";
pub const STOPPED_LOG: &str = "■ Stopped.";
pub const STOPPING_LOG: &str = "■ Stopping after the current action finishes…";
pub const CHAT_ECHO_LOG: &str = "▶ {text}";
pub const RETRY_STEP_LOG: &str = "↻ retrying step";
pub const REVIEW_STARTED_LOG: &str = "🔎 Background review: checking memory and skills…";
pub const REVIEW_FAILED_LOG: &str = "✕ Background review failed";
pub const REVIEW_FAILED_DETAIL_LOG: &str = "✕ Background review failed: {error}";
pub const REVIEW_INVALID_LOG: &str = "✕ Invalid background review reply, ignored.";
pub const REVIEW_NOTHING_LOG: &str = "🔎 Background review: nothing new to save.";
pub const REVIEW_MEMORY_LOG: &str = "🧠 background review → memory: {out}";
pub const SUMMARY_STARTED_LOG: &str = "🗜 Summarizing older history with a compact model…";
pub const SUMMARY_APPLIED_LOG: &str = "🗜 Older history replaced with summary.";
pub const NEAR_LIMIT_LOG: &str =
    "⏱ Approaching cycle limit — isNearLimit signal active in system prompt.";
pub const SIDE_ANSWER_LOG: &str = "💡 Side answer (/btw) for \"{question}\":\n{answer}";
pub const SIDE_FAILED_LOG: &str = "💡 Side question (/btw) failed: {error}";
pub const SIDE_NO_AGENT_LOG: &str =
    "💡 Side question (/btw) unavailable: agent is not ready yet.";
pub const NOTHING_TO_RESUME_LOG: &str = "No agent task to resume.";
pub const RESUMING_LOG: &str = "↻ Resuming agent run";
pub const RESUMED_TASK_LOG: &str = "▶ Continue: {task}";
pub const RUST_STARTED_LOG: &str = "Running a local Rust helper…";
pub const PYTHON_SUCCESS_LOG: &str = "🐍 execute_python: success";
pub const PYTHON_ERROR_LOG: &str = "🐍 execute_python: error";
pub const RUN_CODE_LOG: &str = "🐍 run_code finished";
pub const RUST_HELPER_LOG: &str = "Rust helper: {status}";
pub const EMPTY_FALLBACK_LOG: &str =
    "↪ Model returned empty replies repeatedly — switching to fallback model…";
pub const EMPTY_BUDGET_LOG: &str = "⚠ {summary}";
pub const EMPTY_STOP_LOG: &str = "⛔ {status}";
pub const EMPTY_RETRY_LOG: &str = "⚠ Model returned an empty reply ({streak}/{limit}) — retrying…";
pub const GUARD_RETRY_LOG: &str = "↻ Retry {attempt} for {action_key} ({kind}) in {backoff_ms} ms — {remaining_run} left this run.";
pub const GUARD_PAUSE_LOG: &str = "⏸ Needs your action: {summary}";
pub const SOURCE_SKIPPED_LOG: &str =
    "↪ {tool}: the source refused automated access — trying another source ({count}/{limit}).";
pub const HOPELESS_STOP_LOG: &str = "■ {status}";
pub const HOPELESS_NOTICE_LOG: &str = "💡 The run was stopped automatically: {reason} Try again later, or give another source or instruction.";
pub const SOURCES_BLOCKED_REASON: &str =
    "{count} sources refused automated access (HTTP 401/403), so the data could not be fetched.";
pub const RETRY_BUDGET_REASON: &str =
    "the same steps kept failing and the retry budget ran out. Last error: {summary}";
pub const CONSENT_WAIT_LOG: &str = "🔐 Waiting for permission: {detail}";
pub const APPROVAL_EXPIRED_LOG: &str = "Approval expired because the target tab or site changed.";
pub const DENIED_LOG: &str = "✕ Action denied by user.";
pub const REPEAT_DENIED_LOG: &str = "✕ Skipped an action the user already denied.";
pub const GRANTED_LOG: &str = "✔ Permission granted for this action.";
pub const SAVE_FAILED_LOG: &str = "Could not save permission. Retry or choose Allow once.";
pub const RUN_ALWAYS_LOG: &str = "✔ Always allowed for this agent run. Stop the run to reset; use Settings → AI for persistent auto-allow.";
pub const RUN_ALWAYS_TOOL_LOG: &str =
    "✔ {tool} is allowed for the rest of this run. Other high-risk tools still ask first.";
pub const ALWAYS_ALLOWED_LOG: &str =
    "✔ Always allowed {tool} on {host}. Change it in Permissions & Audit.";
pub const DISPATCH_WHY_LOG: &str = "💭 {why}";
pub const DISPATCH_DONE_LOG: &str = "✅ {summary}";
pub const DISPATCH_STOP_LOG: &str = "⏹ {reason}";
pub const DISPATCH_QUESTION_LOG: &str = "❓ {question}";
pub const CYCLE_LIMIT_LOG: &str =
    "⛔ Auto-Continuation cycle limit ({max_cycles}) reached — paused for review.";
pub const HANDOFF_LOG: &str = "↻ {notice}";
pub const HARNESS_REFLECTOR_LOG: &str =
    "🧠 Harness² Reflector: {saved} lesson(s) saved to Improvement Library";
pub const HARNESS_SELF_JUDGE_LOG: &str = "⚖️ Self-Judge: {issues}";
pub const MCP_OAUTH_OPEN_LOG: &str =
    "🔐 MCP '{server}' requires OAuth authentication — opening login in a new tab…";
pub const MCP_OAUTH_FAILED_LOG: &str = "✕ Failed to start MCP OAuth '{server}': {error}";
pub const CONTEXT_COMPRESSED_LOG: &str =
    "🗜 Context too long — compressing history and retrying…";
pub const CONTEXT_LIMIT_LOG: &str =
    "⚠ API/context limit detected ({error}) — triggering Auto-Handoff…";
pub const MODEL_RETRY_LOG: &str = "⚠ {error} — retrying in {wait_secs}s ({attempt}/{max_retries})";
pub const MODEL_PAUSED_LOG: &str = "⚠ {error} — agent paused";
pub const QUOTA_EXHAUSTED_LOG: &str = "⛔ Model quota is used up ({error}). Add credits at the provider or pick another model in System → AI Model, then continue.";
pub const PAPERBANANA_LOG: &str = "🍌 paperbanana {path}";
pub const REPETITION_TRIMMED_LOG: &str =
    "✂ Repetitive model output — duplicate text trimmed before saving.";
pub const MODEL_TEXT_LOG: &str = "🤖 {model}: {content}";
pub const MODEL_TOOLS_LOG: &str = "🤖 {model} [tools]: {names}";
pub const NARRATION_LOG: &str = "💬 {text}";
pub const SKILL_DRAFT_LOG: &str = "💡 Self-learning: skill draft '{slug}' is ready — save it from Skills or call learn_skill to crystallize it.";
pub const SKILL_CREATED_LOG: &str = "Skill created: {path}";
pub const SKILL_CREATE_FAILED_LOG: &str = "Failed to create skill: {error}";
pub const TEXT_REPLY_FINAL_LOG: &str =
    "Model replied in plain text — treating it as the final answer.";
pub const TOOL_LOOP_BLOCK_LOG: &str =
    "⚠ Tool loop: a repeated call was skipped and the agent was asked to change strategy.";
pub const TOOL_LOOP_HALT_LOG: &str =
    "⏸ Tool loop: the same tool kept failing in an unattended run — paused (click Resume).";
pub const RECALL_LOG: &str = "🔍 recall {id}";
pub const MCP_LIST_CHECK_LOG: &str = "🔌 Checking installed MCP servers";
pub const MCP_TOOLS_CHECK_LOG: &str = "🔌 Checking MCP tools for '{server}'…";
pub const MCP_TOOLS_FAILED_LOG: &str = "✕ Failed to read MCP tools '{server}': ";
pub const MCP_TOOLS_READY_LOG: &str = "🔌 {server}: {count} tools available";
pub const MCP_CALL_START_LOG: &str = "🔌 mcp {server}.{tool}";
pub const MCP_ERROR_LOG: &str = "✕ MCP error: ";
pub const MCP_CALL_DONE_LOG: &str = "🔌 mcp {server}.{tool} finished";
pub const MCP_RESOURCE_ERROR_LOG: &str = "MCP resource error: ";
pub const MCP_RESOURCE_LOG: &str = "🔌 resource {server} {uri}";
pub const MCP_PROMPT_ERROR_LOG: &str = "MCP prompt error: ";
pub const MCP_PROMPT_LOG: &str = "🔌 prompt {server} {name}";
pub const REFS_ATTACHED_LOG: &str = "📎 {count} @-references attached to the prompt.";
pub const REFS_WARNING_LOG: &str = "⚠ @-reference: {warning}";
