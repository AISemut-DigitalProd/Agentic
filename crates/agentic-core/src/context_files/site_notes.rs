use std::fs;
use std::path::PathBuf;

use crate::approval::host_of_url;
use crate::files::cap_hint;

pub const SITE_NOTE_EXTENSION: &str = "md";
pub const SITE_NOTE_HEADER: &str = "[Site notes: ";
const WWW_PREFIX: &str = "www.";
const LABEL_SEPARATOR: char = '.';
const HOST_DASH: char = '-';
const MIN_DOMAIN_LABELS: usize = 2;

#[derive(Debug, Clone)]
pub struct SiteNotes {
    directory: PathBuf,
}

impl SiteNotes {
    pub fn new(directory: PathBuf) -> Self {
        Self { directory }
    }

    pub fn note_path(&self, host: &str) -> PathBuf {
        self.directory.join(note_filename(host))
    }

    pub fn lookup(&self, url: &str) -> Option<String> {
        let host = normalized_host(url)?;
        candidate_hosts(&host)
            .into_iter()
            .find_map(|candidate| self.read_note(&candidate))
    }

    fn read_note(&self, host: &str) -> Option<String> {
        let path = self.note_path(host);
        if !path.is_file() {
            return None;
        }
        let content = fs::read_to_string(path).ok()?;
        let content = content.trim();
        if content.is_empty() {
            return None;
        }
        let capped = cap_hint(content, &note_filename(host));
        Some(format!("{SITE_NOTE_HEADER}{host}]\n{capped}"))
    }
}

fn note_filename(host: &str) -> String {
    format!("{host}.{SITE_NOTE_EXTENSION}")
}

fn normalized_host(url: &str) -> Option<String> {
    let host = host_of_url(url);
    let host = host.strip_prefix(WWW_PREFIX).unwrap_or(&host);
    let valid = !host.is_empty()
        && host
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == HOST_DASH || c == LABEL_SEPARATOR);
    valid.then(|| host.to_string())
}

fn candidate_hosts(host: &str) -> Vec<String> {
    let labels: Vec<&str> = host.split(LABEL_SEPARATOR).collect();
    let separator = LABEL_SEPARATOR.to_string();
    let last_start = labels.len().saturating_sub(MIN_DOMAIN_LABELS);
    (0..=last_start)
        .map(|skip| labels[skip..].join(&separator))
        .filter(|candidate| !candidate.starts_with(LABEL_SEPARATOR))
        .filter(|candidate| !candidate.contains(".."))
        .collect()
}
