use std::fs;
use std::path::Path;

const BULLET: &str = "- ";
const HEADING: char = '#';

pub fn clean_entry(text: &str) -> String {
    text.replace('\n', " ").trim().to_string()
}

pub fn read_entries(path: &Path) -> Vec<String> {
    let Ok(raw) = fs::read_to_string(path) else {
        return Vec::new();
    };
    raw.lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with(HEADING))
        .map(|line| line.strip_prefix(BULLET).unwrap_or(line).trim().to_string())
        .filter(|line| !line.is_empty())
        .collect()
}

pub fn render_entries(title: &str, entries: &[String], budget: usize) -> Result<String, String> {
    let mut body = format!("# {title}\n\n");
    for entry in entries {
        let clean = clean_entry(entry);
        if clean.is_empty() {
            continue;
        }
        let line = format!("{BULLET}{clean}\n");
        if body.chars().count() + line.chars().count() > budget {
            return Err(format!(
                "Memory limit {title} ({budget} characters) reached — delete/replace old entries first."
            ));
        }
        body.push_str(&line);
    }
    Ok(body)
}

pub fn bullet_list(entries: &[String]) -> String {
    entries
        .iter()
        .map(|entry| format!("{BULLET}{entry}\n"))
        .collect()
}
