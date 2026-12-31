use crate::ui_text::Entry;

pub const ENTRIES: &[Entry] = &[
    (
        "wrap_up_log",
        "Anggaran langkah hampir habis — meminta model menyelesaikan jawaban.",
    ),
    ("model_switch_log", "Beralih ke model {label}"),
    (
        "step_limit_log",
        "⏸ Batas langkah tercapai — klik Lanjutkan untuk meneruskan.",
    ),
    (
        "auto_continue_off_log",
        "⏸ Lanjut otomatis dinonaktifkan di Pengaturan — klik Lanjutkan untuk meneruskan.",
    ),
    (
        "paused_log",
        "⏸ Dijeda pengguna — klik Lanjutkan untuk meneruskan.",
    ),
    ("resumed_log", "▶ Melanjutkan eksekusi agent…"),
    ("stopped_log", "■ Dihentikan."),
    (
        "stopping_log",
        "■ Menghentikan setelah aksi saat ini selesai…",
    ),
    ("chat_echo_log", "▶ {text}"),
    ("retry_step_log", "↻ mengulang langkah"),
    (
        "review_started_log",
        "🔎 Tinjauan latar: memeriksa memori dan skill…",
    ),
    ("review_failed_log", "✕ Tinjauan latar gagal"),
    (
        "review_failed_detail_log",
        "✕ Tinjauan latar gagal: {error}",
    ),
    (
        "review_invalid_log",
        "✕ Balasan tinjauan latar tidak valid, diabaikan.",
    ),
    (
        "review_nothing_log",
        "🔎 Tinjauan latar: tidak ada yang perlu disimpan.",
    ),
    ("review_memory_log", "🧠 tinjauan latar → memori: {out}"),
    (
        "summary_started_log",
        "🗜 Meringkas riwayat lama dengan model ringkas…",
    ),
    ("summary_applied_log", "🗜 Riwayat lama diganti ringkasan."),
    (
        "near_limit_log",
        "⏱ Mendekati batas siklus — sinyal isNearLimit aktif di system prompt.",
    ),
    (
        "nothing_to_resume_log",
        "Tidak ada tugas agent untuk dilanjutkan.",
    ),
    ("resuming_log", "↻ Melanjutkan eksekusi agent"),
    ("resumed_task_log", "▶ Lanjutkan: {task}"),
    ("rust_started_log", "Menjalankan helper Rust lokal…"),
    ("python_success_log", "🐍 execute_python: berhasil"),
    ("python_error_log", "🐍 execute_python: gagal"),
    ("run_code_log", "🐍 run_code selesai"),
    ("rust_helper_log", "Helper Rust: {status}"),
    (
        "empty_fallback_log",
        "↪ Model membalas kosong berturut-turut — pindah ke model cadangan…",
    ),
    ("empty_budget_log", "⚠ {summary}"),
    ("empty_stop_log", "⛔ {status}"),
    (
        "empty_retry_log",
        "⚠ Model membalas kosong ({streak}/{limit}) — mencoba lagi…",
    ),
    (
        "guard_retry_log",
        "↻ Percobaan ulang {attempt} untuk {action_key} ({kind}) dalam {backoff_ms} ms — sisa {remaining_run} di eksekusi ini.",
    ),
    ("guard_pause_log", "⏸ Perlu tindakan Anda: {summary}"),
    (
        "source_skipped_log",
        "↪ {tool}: sumber menolak akses otomatis — mencoba sumber lain ({count}/{limit}).",
    ),
    ("hopeless_stop_log", "■ {status}"),
    (
        "hopeless_notice_log",
        "💡 Run dihentikan otomatis: {reason} Coba lagi nanti, atau beri sumber/arahan lain.",
    ),
    (
        "sources_blocked_reason",
        "{count} sumber menolak akses otomatis (HTTP 401/403), jadi datanya tidak bisa diambil.",
    ),
    (
        "retry_budget_reason",
        "langkah yang sama terus gagal dan jatah percobaan ulang habis. Galat terakhir: {summary}",
    ),
    ("dispatch_why_log", "💭 {why}"),
    ("dispatch_done_log", "✅ {summary}"),
    ("dispatch_stop_log", "⏹ {reason}"),
    ("dispatch_question_log", "❓ {question}"),
    (
        "cycle_limit_log",
        "⛔ Batas siklus Lanjut Otomatis ({max_cycles}) tercapai — dijeda untuk ditinjau.",
    ),
    ("handoff_log", "↻ {notice}"),
    (
        "harness_reflector_log",
        "🧠 Harness² Reflector: {saved} pelajaran disimpan ke Improvement Library",
    ),
    ("harness_self_judge_log", "⚖️ Self-Judge: {issues}"),
    (
        "mcp_oauth_open_log",
        "🔐 MCP '{server}' membutuhkan otentikasi OAuth — membuka halaman login di tab baru…",
    ),
    (
        "mcp_oauth_failed_log",
        "✕ Gagal memulai OAuth MCP '{server}': {error}",
    ),
    (
        "context_compressed_log",
        "🗜 Konteks terlalu panjang — meringkas riwayat lalu mencoba lagi…",
    ),
    (
        "context_limit_log",
        "⚠ Limit API/konteks terdeteksi ({error}) — memicu Auto-Handoff…",
    ),
    (
        "model_retry_log",
        "⚠ {error} — mencoba lagi dalam {wait_secs} dtk ({attempt}/{max_retries})",
    ),
    (
        "model_paused_log",
        "⚠ Model tidak tersedia ({error}). Dihentikan tanpa memulai siklus baru. Coba lagi beberapa menit lagi atau ganti model di Pengaturan.",
    ),
    ("paperbanana_log", "🍌 paperbanana {path}"),
    (
        "repetition_trimmed_log",
        "✂ Balasan model berulang — pengulangan dipotong sebelum disimpan.",
    ),
    ("model_tools_log", "🤖 {model} [tools]: {names}"),
    (
        "skill_draft_log",
        "💡 Belajar mandiri: draf skill '{slug}' siap — simpan dari Skills atau panggil learn_skill untuk memantapkannya.",
    ),
    ("skill_created_log", "Skill dibuat: {path}"),
    ("skill_create_failed_log", "Gagal membuat skill: {error}"),
    (
        "tool_loop_block_log",
        "⚠ Loop tool: panggilan berulang dilewati dan agent diminta mengubah strategi.",
    ),
    (
        "tool_loop_halt_log",
        "⏸ Loop tool: tool yang sama terus gagal pada eksekusi tanpa pengawasan — dijeda (klik Lanjutkan).",
    ),
    ("recall_log", "🔍 recall {id}"),
    (
        "mcp_list_check_log",
        "🔌 Memeriksa daftar MCP server terpasang",
    ),
    (
        "mcp_tools_check_log",
        "🔌 Memeriksa tool MCP server '{server}'…",
    ),
    (
        "mcp_tools_failed_log",
        "✕ Gagal membaca tool MCP '{server}':",
    ),
    ("mcp_tools_ready_log", "🔌 {server}: {count} tool tersedia"),
    ("mcp_call_start_log", "🔌 mcp {server}.{tool}"),
    ("mcp_error_log", "✕ Galat MCP:"),
    ("mcp_call_done_log", "🔌 mcp {server}.{tool} selesai"),
    ("mcp_resource_error_log", "Galat resource MCP:"),
    ("mcp_resource_log", "🔌 resource {server} {uri}"),
    ("mcp_prompt_error_log", "Galat prompt MCP:"),
    ("mcp_prompt_log", "🔌 prompt {server} {name}"),
    (
        "side_answer_log",
        "💡 Jawaban sampingan (/btw) untuk \"{question}\":\n{answer}",
    ),
    (
        "side_failed_log",
        "💡 Pertanyaan sampingan (/btw) gagal: {error}",
    ),
    (
        "side_no_agent_log",
        "💡 Pertanyaan sampingan (/btw) belum bisa dijawab: agent belum siap.",
    ),
    (
        "refs_attached_log",
        "📎 {count} rujukan @ dilampirkan ke prompt.",
    ),
    ("refs_warning_log", "⚠ Rujukan @: {warning}"),
];
