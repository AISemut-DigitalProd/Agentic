use std::collections::HashMap;

use super::consent::ProfileConsent;
use crate::memory::store::MemoryStore;
use crate::memory::target::MemoryTarget;
use crate::memory::visit_history::{MAX_VISITS, Visit, VisitHistory};

pub const FAVOURITE_SITE_PREFIX: &str = "Often visits site: ";
pub const PREFERRED_FORMAT_PREFIX: &str = "Often opens format: ";
pub const MIN_VISITS_FOR_FAVOURITE: usize = 5;
pub const MAX_FAVOURITE_SITES: usize = 3;
const SCHEME_SEPARATOR: &str = "://";
const WWW_PREFIX: &str = "www.";
const HOST_END: [char; 4] = ['/', '?', '#', ':'];
const PATH_END: [char; 2] = ['?', '#'];
const KNOWN_FORMATS: [&str; 8] = ["pdf", "mp4", "mp3", "epub", "docx", "xlsx", "pptx", "csv"];

pub fn learn_from_visits(
    consent: &ProfileConsent,
    history: &VisitHistory,
    store: &MemoryStore,
) -> Result<usize, String> {
    if !consent.is_granted() {
        return Ok(0);
    }
    let visits = history.since(0, "", MAX_VISITS);
    let sites = top_by_count(count_by(&visits, site_of), MAX_FAVOURITE_SITES)
        .into_iter()
        .map(|site| format!("{FAVOURITE_SITE_PREFIX}{site}"));
    let formats = top_by_count(count_by(&visits, format_of), KNOWN_FORMATS.len())
        .into_iter()
        .map(|format| format!("{PREFERRED_FORMAT_PREFIX}{format}"));
    let existing = store.list(MemoryTarget::User);
    let mut added = 0;
    for entry in sites.chain(formats) {
        if existing.contains(&entry) {
            continue;
        }
        store.add(MemoryTarget::User, &entry)?;
        added += 1;
    }
    Ok(added)
}

fn count_by(visits: &[Visit], key: fn(&str) -> Option<String>) -> HashMap<String, usize> {
    let mut counts = HashMap::new();
    for visit in visits {
        if let Some(name) = key(&visit.url) {
            *counts.entry(name).or_insert(0) += 1;
        }
    }
    counts
}

fn top_by_count(counts: HashMap<String, usize>, limit: usize) -> Vec<String> {
    let mut ranked: Vec<(String, usize)> = counts
        .into_iter()
        .filter(|(_, count)| *count >= MIN_VISITS_FOR_FAVOURITE)
        .collect();
    ranked.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    ranked
        .into_iter()
        .take(limit)
        .map(|(name, _)| name)
        .collect()
}

fn site_of(url: &str) -> Option<String> {
    let (_, rest) = url.split_once(SCHEME_SEPARATOR)?;
    let host = rest.split(HOST_END).next()?.to_lowercase();
    let host = host.strip_prefix(WWW_PREFIX).unwrap_or(&host).to_string();
    (!host.is_empty()).then_some(host)
}

fn format_of(url: &str) -> Option<String> {
    let path = url.split(PATH_END).next()?;
    let extension = path.rsplit_once('.')?.1.to_lowercase();
    KNOWN_FORMATS
        .contains(&extension.as_str())
        .then_some(extension)
}
