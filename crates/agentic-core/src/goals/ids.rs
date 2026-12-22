pub(super) fn non_empty(text: &str, error: &str) -> Result<String, String> {
    match text.trim() {
        "" => Err(error.to_string()),
        trimmed => Ok(trimmed.to_string()),
    }
}

pub(super) fn next_id<'a>(prefix: &str, existing: impl Iterator<Item = &'a str>) -> String {
    let highest = existing
        .filter_map(|id| id.strip_prefix(prefix)?.parse::<u64>().ok())
        .max()
        .unwrap_or(0);
    format!("{prefix}{}", highest + 1)
}
