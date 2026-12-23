use std::fs;
use std::io;
use std::path::PathBuf;

use crate::approval::{host_of_url, is_web_url};
use crate::files::cap_hint;

pub const SITE_NOTE_EXTENSION: &str = "md";
pub const SITE_NOTE_HEADER: &str = "[Site notes: ";
const WWW_PREFIX: &str = "www.";
const LABEL_SEPARATOR: char = '.';
const HOST_DASH: char = '-';
const MIN_DOMAIN_LABELS: usize = 2;
const DEFAULT_SCHEME: &str = "https://";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SiteNoteEntry {
    pub host: String,
    pub text: String,
}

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

    pub fn list(&self) -> Vec<SiteNoteEntry> {
        let Ok(entries) = fs::read_dir(&self.directory) else {
            return Vec::new();
        };
        let mut notes: Vec<SiteNoteEntry> = entries
            .filter_map(Result::ok)
            .filter_map(|entry| {
                let path = entry.path();
                let host = path.file_stem()?.to_str()?.to_string();
                let is_note = path
                    .extension()
                    .is_some_and(|ext| ext == SITE_NOTE_EXTENSION);
                let text = fs::read_to_string(&path).ok()?;
                (is_note && normalized_host(&format!("{DEFAULT_SCHEME}{host}")).is_some())
                    .then_some(SiteNoteEntry { host, text })
            })
            .collect();
        notes.sort_by(|a, b| a.host.cmp(&b.host));
        notes
    }

    pub fn save(&self, site: &str, text: &str) -> io::Result<String> {
        let host = site_host(site).ok_or(io::ErrorKind::InvalidInput)?;
        fs::create_dir_all(&self.directory)?;
        fs::write(self.note_path(&host), text.trim())?;
        Ok(host)
    }

    pub fn delete(&self, site: &str) -> io::Result<()> {
        let host = site_host(site).ok_or(io::ErrorKind::InvalidInput)?;
        match fs::remove_file(self.note_path(&host)) {
            Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
            _ => Ok(()),
        }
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

fn site_host(site: &str) -> Option<String> {
    let site = site.trim();
    let host = if is_web_url(site) {
        normalized_host(site)?
    } else {
        normalized_host(&format!("{DEFAULT_SCHEME}{site}")).filter(|_| !site.contains('/'))?
    };
    host.split(LABEL_SEPARATOR)
        .all(|label| !label.is_empty())
        .then_some(host)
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
