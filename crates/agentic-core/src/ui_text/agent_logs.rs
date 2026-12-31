pub const WRAP_UP_LOG: &str = "Step budget nearly used up — asking the model to wrap up.";
pub const MODEL_SWITCH_LOG: &str = "Switching to model {label}";
pub const STEP_LIMIT_LOG: &str = "⏸ Step soft limit reached — click Resume to continue.";
pub const TOKEN_BUDGET_LOG: &str = "⏸ This run used {used} tokens, over its {limit}-token budget — click Resume to allow another budget.";
pub const AUTO_CONTINUE_OFF_LOG: &str =
    "⏸ Auto-Continuation is disabled in Settings — click Resume to continue.";
pub const PAUSED_LOG: &str = "⏸ Paused by user — click Resume to continue.";
pub const RESUMED_LOG: &str = "▶ Melanjutkan eksekusi agent…";
pub const STOPPED_LOG: &str = "■ Stopped.";
pub const STOPPING_LOG: &str = "■ Stopping after the current action finishes…";
pub const CHAT_ECHO_LOG: &str = "▶ {text}";
pub const RETRY_STEP_LOG: &str = "↻ retrying step";
pub const REVIEW_STARTED_LOG: &str = "🔎 Tinjauan latar: memeriksa memori dan skill…";
pub const REVIEW_FAILED_LOG: &str = "✕ Tinjauan latar gagal";
pub const REVIEW_FAILED_DETAIL_LOG: &str = "✕ Tinjauan latar gagal: {error}";
pub const REVIEW_INVALID_LOG: &str = "✕ Balasan tinjauan latar tidak valid, diabaikan.";
pub const REVIEW_NOTHING_LOG: &str = "🔎 Tinjauan latar: tidak ada yang perlu disimpan.";
pub const REVIEW_MEMORY_LOG: &str = "🧠 tinjauan latar → memori: {out}";
pub const SUMMARY_STARTED_LOG: &str = "🗜 Meringkas riwayat lama dengan model ringkas…";
pub const SUMMARY_APPLIED_LOG: &str = "🗜 Riwayat lama diganti ringkasan.";
pub const SUMMARY_PENDING_LOG: &str = "🗜 A history summary is already running.";
pub const NOTHING_TO_COMPACT_LOG: &str = "🗜 History is not long enough to compact yet.";
pub const NEAR_LIMIT_LOG: &str =
    "⏱ Mendekati batas siklus — sinyal isNearLimit aktif di system prompt.";
pub const SIDE_ANSWER_LOG: &str = "💡 Jawaban sampingan (/btw) untuk \"{question}\":\n{answer}";
pub const SIDE_FAILED_LOG: &str = "💡 Pertanyaan sampingan (/btw) gagal: {error}";
pub const SIDE_NO_AGENT_LOG: &str =
    "💡 Pertanyaan sampingan (/btw) belum bisa dijawab: agent belum siap.";
pub const NOTHING_TO_RESUME_LOG: &str = "No agent task to resume.";
pub const RESUMING_LOG: &str = "↻ Resuming agent run";
pub const RESUMED_TASK_LOG: &str = "▶ Continue: {task}";
pub const RUST_STARTED_LOG: &str = "Running a local Rust helper…";
pub const PYTHON_SUCCESS_LOG: &str = "🐍 execute_python: success";
pub const PYTHON_ERROR_LOG: &str = "🐍 execute_python: error";
pub const RUN_CODE_LOG: &str = "🐍 run_code selesai";
pub const RUST_HELPER_LOG: &str = "Rust helper: {status}";
pub const EMPTY_FALLBACK_LOG: &str =
    "↪ Model membalas kosong berturut-turut — pindah ke model cadangan…";
pub const EMPTY_BUDGET_LOG: &str = "⚠ {summary}";
pub const EMPTY_STOP_LOG: &str = "⛔ {status}";
pub const EMPTY_RETRY_LOG: &str = "⚠ Model membalas kosong ({streak}/{limit}) — mencoba lagi…";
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
pub const REPEAT_CALL_LOG: &str = "✕ Skipped a call that already ran with the same arguments.";
pub const SEARCH_BUDGET_LOG: &str =
    "✕ Skipped a web search: the search limit for this run was reached.";
pub const REPEAT_DENIED_LOG: &str = "✕ Skipped an action the user already denied.";
pub const DENIAL_LIMIT_LOG: &str =
    "✕ The user declined several actions, so no more permission requests this run.";
pub const GRANTED_LOG: &str = "✔ Permission granted for this action.";
pub const SAVE_FAILED_LOG: &str = "Could not save permission. Retry or choose Allow once.";
pub const RUN_ALWAYS_LOG: &str = "✔ Always allowed for this agent run. Stop the run to reset; use Settings → Agent for persistent auto-allow.";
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
    "🔐 MCP '{server}' membutuhkan otentikasi OAuth — membuka halaman login di tab baru…";
pub const MCP_OAUTH_FAILED_LOG: &str = "✕ Failed to start MCP OAuth '{server}': {error}";
pub const CONTEXT_COMPRESSED_LOG: &str =
    "🗜 Konteks terlalu panjang — meringkas riwayat lalu mencoba lagi…";
pub const CONTEXT_LIMIT_LOG: &str =
    "⚠ Limit API/konteks terdeteksi ({error}) — memicu Auto-Handoff…";
pub const MODEL_RETRY_LOG: &str = "⚠ {error} — retrying in {wait_secs}s ({attempt}/{max_retries})";
pub const MODEL_PAUSED_LOG: &str = "⚠ Model unavailable ({error}). Stopped without starting a new cycle. Try again in a few minutes or switch the model in Settings.";
pub const QUOTA_EXHAUSTED_LOG: &str = "⛔ Model quota is used up ({error}). Add credits at the provider or pick another model in System → AI Model, then continue.";
pub const BILLING_EXHAUSTED_LOG: &str = "⛔ The provider says credits or balance ran out ({error}). Top up the account or pick another model in System → AI Model, then continue.";
pub const CONTENT_POLICY_LOG: &str = "⛔ The provider refused this request on content policy grounds ({error}). Rephrase the task or pick another model, then continue.";
pub const MODEL_NOT_FOUND_LOG: &str =
    "⚠ Model not available ({error}) — switching to another model.";
pub const IMAGES_DROPPED_LOG: &str =
    "🗜 Request too large — images removed from the conversation, retrying…";
pub const REASONING_STRIPPED_LOG: &str =
    "🧠 Provider rejected the saved reasoning — it was removed, retrying…";
pub const PAPERBANANA_LOG: &str = "🍌 paperbanana {path}";
pub const REPETITION_TRIMMED_LOG: &str =
    "✂ Balasan model berulang — pengulangan dipotong sebelum disimpan.";
pub const MODEL_TOOLS_LOG: &str = "🤖 {model} [tools]: {names}";
pub const NARRATION_LOG: &str = "💬 {text}";
pub const SKILL_DRAFT_LOG: &str = "💡 Self-learning: skill draft '{slug}' is ready — save it from Skills or call learn_skill to crystallize it.";
pub const SKILL_CREATED_LOG: &str = "Skill dibuat: {path}";
pub const SKILL_CREATE_FAILED_LOG: &str = "Failed to create skill: {error}";
pub const TOOL_LOOP_BLOCK_LOG: &str =
    "⚠ Tool loop: a repeated call was skipped and the agent was asked to change strategy.";
pub const TOOL_LOOP_HALT_LOG: &str =
    "⏸ Tool loop: the same tool kept failing in an unattended run — paused (click Resume).";
pub const RECALL_LOG: &str = "🔍 recall {id}";
pub const MCP_LIST_CHECK_LOG: &str = "🔌 Memeriksa daftar MCP server terpasang";
pub const MCP_TOOLS_CHECK_LOG: &str = "🔌 Memeriksa tool MCP server '{server}'…";
pub const MCP_TOOLS_FAILED_LOG: &str = "✕ Failed to read MCP tools '{server}': ";
pub const MCP_TOOLS_READY_LOG: &str = "🔌 {server}: {count} tools available";
pub const MCP_CALL_START_LOG: &str = "🔌 mcp {server}.{tool}";
pub const MCP_ERROR_LOG: &str = "✕ MCP error: ";
pub const MCP_CALL_DONE_LOG: &str = "🔌 mcp {server}.{tool} selesai";
pub const MCP_RESOURCE_ERROR_LOG: &str = "MCP resource error: ";
pub const MCP_RESOURCE_LOG: &str = "🔌 resource {server} {uri}";
pub const MCP_PROMPT_ERROR_LOG: &str = "MCP prompt error: ";
pub const MCP_PROMPT_LOG: &str = "🔌 prompt {server} {name}";
pub const REFS_ATTACHED_LOG: &str = "📎 {count} @-references attached to the prompt.";
pub const REFS_WARNING_LOG: &str = "⚠ @-reference: {warning}";
