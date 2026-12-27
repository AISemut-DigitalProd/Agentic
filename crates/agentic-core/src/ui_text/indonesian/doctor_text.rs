use crate::ui_text::Entry;

pub const ENTRIES: &[Entry] = &[
    ("doctor_browser_label", "Koneksi browser"),
    ("doctor_browser_connected", "Terhubung"),
    ("doctor_browser_disconnected", "Browser belum terhubung"),
    ("doctor_keys_label", "Kunci API"),
    ("doctor_no_keys", "Belum ada kunci API yang diatur"),
    ("doctor_keys_responded", "{count} kunci merespons"),
    ("doctor_key_rejected", "{key} ditolak"),
    ("doctor_key_failed", "{key} gagal: {error}"),
    ("doctor_not_on_path", "{program} tidak ditemukan di PATH"),
    (
        "doctor_fix_whisper",
        "Pasang whisper.cpp untuk transkripsi lokal",
    ),
    (
        "doctor_fix_tesseract",
        "Pasang tesseract untuk membaca teks di layar",
    ),
    (
        "doctor_fix_bubblewrap",
        "Pasang bubblewrap untuk menjalankan perintah di sandbox",
    ),
    ("doctor_fix_ollama", "Pasang Ollama untuk model lokal"),
    (
        "doctor_fix_api_key",
        "Buka pengaturan kunci untuk mengganti kunci yang gagal",
    ),
    ("doctor_fix_browser", "Sambungkan ulang sesi browser"),
];
