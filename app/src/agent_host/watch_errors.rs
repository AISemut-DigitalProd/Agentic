use agentic_core::watch::{
    EMPTY_TARGET, EMPTY_WATCH_URL, INTERVAL_TOO_SHORT, MISSING_TARGET, NO_BROWSER_FALLBACK,
    TOO_MANY_WATCHES, UNKNOWN_CONDITION,
};

const LOCALIZED_ERRORS: [(&str, &str); 7] = [
    (EMPTY_WATCH_URL, "Enter a page URL first."),
    (MISSING_TARGET, "Enter a CSS selector first."),
    (UNKNOWN_CONDITION, "Unrecognized watch condition."),
    (
        INTERVAL_TOO_SHORT,
        "Watch interval is too short; minimum is 60 seconds.",
    ),
    (
        TOO_MANY_WATCHES,
        "Active watches limit reached. Remove one before adding another.",
    ),
    (
        NO_BROWSER_FALLBACK,
        "Element not found. Check the CSS selector, or the page may require a browser to load.",
    ),
    (
        EMPTY_TARGET,
        "Element is empty or not found.",
    ),
];

pub(super) fn localize_watch_error(error: String) -> String {
    LOCALIZED_ERRORS
        .iter()
        .find(|(source, _)| *source == error)
        .map_or(error, |(_, localized)| (*localized).to_string())
}
