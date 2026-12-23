use crate::ui_text::Entry;

pub const ENTRIES: &[Entry] = &[
    ("window_title", "AISemut_Agentic"),
    (
        "app_start_failed",
        "gagal menjalankan AISemut_Agentic: {error}",
    ),
    ("new_tab_title", "Tab Baru"),
    ("untitled_thread", "Tanpa judul"),
    ("idle_status", "Siaga"),
    ("hot_bookmarks_label", "Bookmark Favorit"),
    ("empty_categories_label", "Belum ada kategori"),
    ("manage_hot_bookmarks_label", "Kelola Bookmark Favorit…"),
    ("upload_prompt", "Izinkan AISemut memilih berkas ini?"),
    ("cancel_button", "Batal"),
    ("upload_allow_button", "Izinkan Satu Unggahan"),
    ("upload_details", "{path}\n\nSitus web: {origin}"),
    (
        "webmcp_consent_detail",
        "Situs ini dapat menyediakan tool WebMCP. Izinkan hanya situs yang Anda percaya.",
    ),
    ("webmcp_deny_button", "Tolak"),
    ("webmcp_allow_button", "Izinkan"),
    (
        "webmcp_consent_prompt",
        "Izinkan {host} mendaftarkan tool AI?",
    ),
];
