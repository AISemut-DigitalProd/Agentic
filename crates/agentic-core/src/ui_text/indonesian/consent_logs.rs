use crate::ui_text::Entry;

pub const ENTRIES: &[Entry] = &[
    ("consent_wait_log", "🔐 Menunggu izin: {detail}"),
    (
        "approval_expired_log",
        "Persetujuan kedaluwarsa karena tab atau situs tujuan berubah.",
    ),
    ("denied_log", "✕ Aksi ditolak pengguna."),
    (
        "repeat_call_log",
        "✕ Panggilan yang sudah dijalankan dengan argumen sama dilewati.",
    ),
    (
        "search_budget_log",
        "✕ Pencarian web dilewati: batas pencarian untuk eksekusi ini tercapai.",
    ),
    (
        "repeat_denied_log",
        "✕ Aksi yang sudah ditolak tidak dijalankan lagi.",
    ),
    (
        "denial_limit_log",
        "✕ Pengguna sudah menolak beberapa aksi, jadi tidak ada permintaan izin lagi di run ini.",
    ),
    ("granted_log", "✔ Izin diberikan untuk aksi ini."),
    (
        "save_failed_log",
        "Izin gagal disimpan. Coba lagi atau pilih Izinkan sekali.",
    ),
    (
        "run_always_log",
        "✔ Selalu diizinkan selama eksekusi agent ini. Hentikan eksekusi untuk mengatur ulang; gunakan Pengaturan → Agen untuk izin otomatis permanen.",
    ),
    (
        "run_always_tool_log",
        "✔ {tool} diizinkan sampai eksekusi ini selesai. Tool berisiko tinggi lain tetap minta izin dulu.",
    ),
    (
        "always_allowed_log",
        "✔ {tool} selalu diizinkan di {host}. Ubah di Permissions & Audit.",
    ),
    (
        "quota_exhausted_log",
        "⛔ Kuota model habis ({error}). Tambah kredit di penyedia atau pilih model lain di Sistem → Model AI, lalu lanjutkan.",
    ),
    (
        "billing_exhausted_log",
        "⛔ Penyedia menyatakan kredit atau saldo habis ({error}). Isi ulang akun atau pilih model lain di Sistem → Model AI, lalu lanjutkan.",
    ),
    (
        "content_policy_log",
        "⛔ Penyedia menolak permintaan ini karena kebijakan konten ({error}). Ubah rumusan tugas atau pilih model lain, lalu lanjutkan.",
    ),
    (
        "model_not_found_log",
        "⚠ Model tidak tersedia ({error}) — beralih ke model lain.",
    ),
    (
        "images_dropped_log",
        "🗜 Permintaan terlalu besar — gambar dihapus dari percakapan, mencoba lagi…",
    ),
    (
        "reasoning_stripped_log",
        "🧠 Penyedia menolak penalaran tersimpan — dihapus, mencoba lagi…",
    ),
];
