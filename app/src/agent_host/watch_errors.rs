use agentic_core::watch::{
    EMPTY_TARGET, EMPTY_WATCH_URL, INTERVAL_TOO_SHORT, MISSING_TARGET, NO_BROWSER_FALLBACK,
    TOO_MANY_WATCHES, UNKNOWN_CONDITION,
};

const LOCALIZED_ERRORS: [(&str, &str); 7] = [
    (EMPTY_WATCH_URL, "Isi alamat halaman dulu."),
    (MISSING_TARGET, "Isi bagian halaman (selector CSS) dulu."),
    (UNKNOWN_CONDITION, "Kondisi pantauan tidak dikenali."),
    (
        INTERVAL_TOO_SHORT,
        "Jeda pantauan terlalu singkat, minimal 60 detik.",
    ),
    (
        TOO_MANY_WATCHES,
        "Pantauan aktif sudah penuh. Hapus satu dulu sebelum menambah.",
    ),
    (
        NO_BROWSER_FALLBACK,
        "Bagian halaman itu tidak ditemukan. Periksa selector CSS-nya, atau halaman ini perlu browser untuk dibaca.",
    ),
    (
        EMPTY_TARGET,
        "Bagian halaman itu kosong atau tidak ditemukan.",
    ),
];

pub(super) fn localize_watch_error(error: String) -> String {
    LOCALIZED_ERRORS
        .iter()
        .find(|(source, _)| *source == error)
        .map_or(error, |(_, localized)| (*localized).to_string())
}
