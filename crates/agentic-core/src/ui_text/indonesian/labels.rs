use crate::ui_text::Entry;

pub const ENTRIES: &[Entry] = &[
    ("base_url_required_error", "URL model wajib diisi."),
    (
        "base_url_scheme_error",
        "URL model harus diawali http:// atau https://.",
    ),
    (
        "embed_url_scheme_error",
        "URL embeddings harus diawali http:// atau https://.",
    ),
    (
        "embed_pair_error",
        "Isi URL dan model embeddings bersamaan, atau kosongkan keduanya.",
    ),
    (
        "sandbox_mode_error",
        "Mode sandbox harus auto, bwrap, atau docker.",
    ),
    (
        "whisper_model_error",
        "Berkas model Whisper tidak ditemukan.",
    ),
    ("default_model_label", "Model utama"),
    (
        "model_not_configured_error",
        "Model belum diatur. Atur URL model dan nama model di Pengaturan.",
    ),
    (
        "no_models_error",
        "Belum ada model AI yang terhubung. Buka halaman Model AI lalu tambahkan model.",
    ),
    (
        "connection_timeout_error",
        "Waktu habis menunggu jawaban model.",
    ),
    ("model_name_required_error", "Pilih atau isi nama model."),
    (
        "model_label_taken_error",
        "Nama tampilan ini sudah dipakai model lain.",
    ),
    ("model_entry_missing_error", "Model tidak ditemukan."),
];
