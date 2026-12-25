use agentic_core::hot_bookmarks::{
    CATEGORY_NAME_REJECTED, CATEGORY_NOT_FOUND, ITEM_NOT_FOUND, URL_REJECTED,
};

const LOCALIZED_ERRORS: [(&str, &str); 4] = [
    (
        URL_REJECTED,
        "Alamat tidak valid. Gunakan alamat situs seperti https://contoh.com.",
    ),
    (CATEGORY_NAME_REJECTED, "Nama kategori tidak boleh kosong."),
    (CATEGORY_NOT_FOUND, "Kategori itu sudah tidak ada."),
    (ITEM_NOT_FOUND, "Bookmark itu sudah tidak ada."),
];

pub(super) fn localize_bookmark_error(error: String) -> String {
    LOCALIZED_ERRORS
        .iter()
        .find(|(source, _)| *source == error)
        .map_or(error, |(_, localized)| (*localized).to_string())
}
