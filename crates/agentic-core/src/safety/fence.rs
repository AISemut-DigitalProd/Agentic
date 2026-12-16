const MAX_LABEL_CHARS: usize = 40;
const DEFAULT_LABEL: &str = "content";
const FENCE_OPEN_PREFIX: &str = "<untrusted_";
const NEUTRALIZED_TAGS: [(&str, &str); 4] = [
    ("</untrusted_", "[untrusted-tag-close]"),
    ("<untrusted_", "[untrusted-tag-open]"),
    ("</system>", "[system-tag-close]"),
    ("<system>", "[system-tag-open]"),
];

pub fn fence_untrusted_content(label: &str, content: &str) -> String {
    let label: String = label
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-'))
        .take(MAX_LABEL_CHARS)
        .collect();
    let label = if label.is_empty() {
        DEFAULT_LABEL.to_string()
    } else {
        label
    };
    let clean = NEUTRALIZED_TAGS
        .iter()
        .fold(content.to_string(), |text, (needle, replacement)| {
            replace_ascii_ci(&text, needle, replacement)
        });
    format!("<untrusted_{label}>\n{clean}\n</untrusted_{label}>")
}

pub fn unfence(content: &str) -> String {
    let inner = strip_outer_fence(content).unwrap_or(content);
    NEUTRALIZED_TAGS
        .iter()
        .fold(inner.to_string(), |text, (original, placeholder)| {
            text.replace(placeholder, original)
        })
}

fn strip_outer_fence(content: &str) -> Option<&str> {
    let rest = content.strip_prefix(FENCE_OPEN_PREFIX)?;
    let (label, body) = rest.split_once(">\n")?;
    let closing = format!("\n</untrusted_{label}>");
    let end = body.rfind(&closing)?;
    Some(&body[..end])
}

fn replace_ascii_ci(haystack: &str, needle: &str, replacement: &str) -> String {
    let lower = haystack.to_ascii_lowercase();
    let mut out = String::with_capacity(haystack.len());
    let mut start = 0;
    while let Some(position) = lower[start..].find(needle) {
        let at = start + position;
        out.push_str(&haystack[start..at]);
        out.push_str(replacement);
        start = at + needle.len();
    }
    out.push_str(&haystack[start..]);
    out
}
