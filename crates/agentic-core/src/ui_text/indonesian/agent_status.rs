use crate::ui_text::Entry;

pub const ENTRIES: &[Entry] = &[
    ("running_status", "Berjalan"),
    ("unlimited_steps", "∞"),
    ("done_status", "Selesai"),
    ("stopped_status", "Dihentikan"),
    ("paused_status", "Dijeda"),
    ("paused_model_error_status", "Dijeda (galat model)"),
    ("paused_blocked_status", "Dijeda (terblokir)"),
    (
        "retry_budget_stop_status",
        "Dihentikan (jatah percobaan ulang habis)",
    ),
    (
        "sources_blocked_stop_status",
        "Dihentikan (semua sumber menolak akses)",
    ),
    ("step_limit_status", "Dijeda (batas langkah)"),
    ("token_budget_status", "Dijeda (jatah token)"),
    (
        "token_budget_log",
        "⏸ Run ini sudah memakai {used} token, melewati jatah {limit} token — klik Lanjutkan untuk memberi jatah baru.",
    ),
    ("python_limit_status", "Dijeda (batas retry Python)"),
    ("tool_loop_halt_status", "Dijeda (loop tool)"),
    ("cycle_limit_status", "Dijeda (batas siklus)"),
    ("auto_continue_off_status", "Dijeda (lanjut otomatis mati)"),
    ("waiting_permission_status", "Menunggu izin"),
    ("waiting_reply_status", "Menunggu balasan Anda"),
    ("oauth_wait_status", "Menunggu OAuth MCP"),
    (
        "empty_budget_stop_status",
        "Berhenti: model terus membalas kosong dan anggaran retry habis",
    ),
    (
        "empty_no_fallback_status",
        "Berhenti: model membalas kosong dan tidak ada model cadangan",
    ),
    ("status_job_step", "Tugas #{cycle} · Langkah {step}/{total}"),
    ("status_step", "Langkah {step}/{total}"),
    ("status_job_running", "Tugas #{cycle} · Berjalan"),
    (
        "status_handoff_notice",
        "Lanjut Otomatis… Tugas #{cycle} ({reason})",
    ),
    (
        "stream_step_notice",
        "Langkah {step} — Memeriksa halaman & merencanakan…",
    ),
    (
        "summary_pending_log",
        "🗜 Ringkasan riwayat sedang berjalan.",
    ),
    (
        "nothing_to_compact_log",
        "🗜 Riwayat belum cukup panjang untuk diringkas.",
    ),
];
