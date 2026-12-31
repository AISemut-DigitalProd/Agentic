pub fn contains_any(haystack: &str, markers: &[&str]) -> bool {
    markers
        .iter()
        .any(|marker| contains_marker(haystack, marker))
}

fn contains_marker(haystack: &str, marker: &str) -> bool {
    haystack.match_indices(marker).any(|(start, _)| {
        let before = haystack[..start].chars().next_back();
        let after = haystack[start + marker.len()..].chars().next();
        !before.is_some_and(|c| c.is_ascii_digit()) && !after.is_some_and(|c| c.is_ascii_digit())
    })
}
