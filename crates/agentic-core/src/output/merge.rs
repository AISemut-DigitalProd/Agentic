pub const MAX_ARTIFACT_BYTES: usize = 2 * 1024 * 1024;
const BODY_OPEN: &str = "<body";
const BODY_CLOSE: &str = "</body>";

pub fn merge_append_html(existing: &str, chunk: &str) -> Result<String, String> {
    let inner = body_inner(chunk).unwrap_or(chunk);
    let lower = existing.to_ascii_lowercase();
    let merged = match lower.rfind(BODY_CLOSE) {
        Some(position) => {
            let mut out = String::with_capacity(existing.len() + inner.len() + 2);
            out.push_str(existing[..position].trim_end());
            out.push('\n');
            out.push_str(inner.trim());
            out.push('\n');
            out.push_str(&existing[position..]);
            out
        }
        None => format!("{}\n{}", existing.trim_end(), inner.trim()),
    };
    if merged.len() > MAX_ARTIFACT_BYTES {
        return Err(format!(
            "append would exceed the 2 MiB artifact ceiling ({} + {} bytes)",
            existing.len(),
            inner.len()
        ));
    }
    Ok(merged)
}

fn body_inner(html: &str) -> Option<&str> {
    let lower = html.to_ascii_lowercase();
    let body_start = lower.find(BODY_OPEN)?;
    let open_end = lower[body_start..].find('>')? + body_start + 1;
    let close = lower.rfind(BODY_CLOSE)?;
    (close >= open_end).then(|| &html[open_end..close])
}
