use crate::ui_text::Entry;

pub const ENTRIES: &[Entry] = &[
    ("warning_error_log", "⚠ {error}"),
    ("page_event_log", "🪟 {event}"),
    (
        "models_loading",
        "Model AI masih dimuat — coba lagi sebentar lagi.",
    ),
    (
        "single_model_hint",
        "ℹ Hanya 1 model AI terdaftar — tambahkan model cadangan di Sistem → Model AI agar otomatis fallback saat 502/timeout.",
    ),
    (
        "output_open_failed",
        "⚠ Keluaran itu tidak dapat dibuka di tab.",
    ),
    (
        "resume_while_running",
        "Hentikan agent yang berjalan sebelum melanjutkan eksekusi lain.",
    ),
    (
        "switch_while_running",
        "Hentikan agent yang berjalan sebelum berpindah thread.",
    ),
    ("thread_not_found", "Percakapan itu tidak dapat dimuat."),
    (
        "setup_superseded",
        "Pengaturan yang lebih baru sedang dimuat.",
    ),
    (
        "settings_busy_message",
        "Agen sedang berjalan. Hentikan dulu sebelum menyimpan pengaturan.",
    ),
    (
        "settings_invalid_form_message",
        "Isi formulir tidak dapat dibaca.",
    ),
    (
        "settings_saved_reloading_message",
        "Tersimpan. Memuat ulang model…",
    ),
    (
        "settings_reloaded_message",
        "Tersimpan. Model baru siap dipakai.",
    ),
    (
        "settings_reload_failed_message",
        "Tersimpan, tetapi model gagal dimuat: {error}",
    ),
    ("settings_save_failed_message", "Gagal menyimpan: {error}"),
    ("settings_connected_message", "Terhubung ke {name}"),
    ("connection_tools_work", "Pemanggilan tool berfungsi."),
    (
        "connection_tools_missing",
        "Model ini tidak memanggil tool, jadi agen memakai mode aksi JSON yang lebih lambat.",
    ),
    ("settings_test_failed_message", "Gagal: {error}"),
    (
        "settings_test_hinted_message",
        "Gagal: {hint} Detail: {error}",
    ),
    (
        "connection_quota_hint",
        "Kuota atau kredit di penyedia sudah habis.",
    ),
    (
        "connection_rate_limit_hint",
        "Penyedia sedang membatasi permintaan. Coba lagi sebentar lagi.",
    ),
    (
        "connection_auth_hint",
        "Kunci API ditolak atau ID model tidak ada.",
    ),
    (
        "approval_rule_removed",
        "Agent akan bertanya setiap kali untuk izin ini.",
    ),
    ("approvals_reset", "Semua izin tersimpan telah direset."),
    (
        "approvals_reset_failed",
        "Izin tersimpan gagal direset. Coba lagi.",
    ),
    (
        "approval_remove_failed",
        "Izin ini gagal dihapus. Coba lagi.",
    ),
];
