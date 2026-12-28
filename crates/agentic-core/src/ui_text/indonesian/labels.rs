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
        "Belum ada model AI yang diatur. Buka Sistem → Model AI.",
    ),
    (
        "connection_timeout_error",
        "Waktu habis menunggu jawaban model.",
    ),
];
