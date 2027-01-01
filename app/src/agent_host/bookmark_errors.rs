use agentic_core::hot_bookmarks::{
    CATEGORY_NAME_REJECTED, CATEGORY_NOT_FOUND, ITEM_NOT_FOUND, URL_REJECTED,
};

const LOCALIZED_ERRORS: [(&str, &str); 4] = [
    (
        URL_REJECTED,
        "Invalid URL. Use a site address like https://example.com.",
    ),
    (CATEGORY_NAME_REJECTED, "Category name cannot be empty."),
    (CATEGORY_NOT_FOUND, "That category no longer exists."),
    (ITEM_NOT_FOUND, "That bookmark no longer exists."),
];

pub(super) fn localize_bookmark_error(error: String) -> String {
    LOCALIZED_ERRORS
        .iter()
        .find(|(source, _)| *source == error)
        .map_or(error, |(_, localized)| (*localized).to_string())
}
