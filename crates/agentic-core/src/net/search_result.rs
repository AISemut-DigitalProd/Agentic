pub(super) fn format_result(number: usize, title: &str, href: &str, snippet: &str) -> String {
    format!("{number}. {title}\n   {href}\n   {snippet}")
}
