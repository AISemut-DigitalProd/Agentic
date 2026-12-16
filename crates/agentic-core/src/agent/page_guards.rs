use std::path::PathBuf;
use std::time::{Duration, Instant};

pub const GUARD_TTL: Duration = Duration::from_secs(45);
pub const MAX_GUARD_EVENTS: usize = 32;
const HTTPS_SCHEME: &str = "https://";
const FRAGMENT: char = '#';

#[derive(Debug, Default)]
pub struct PageGuards {
    confirm: Option<(Instant, bool)>,
    upload: Option<(Instant, PathBuf, String)>,
    events: Vec<String>,
}

impl PageGuards {
    pub fn queue_confirm(&mut self, accept: bool, now: Instant) {
        self.confirm = Some((now + GUARD_TTL, accept));
    }

    pub fn take_confirm(&mut self, now: Instant) -> bool {
        self.confirm
            .take()
            .is_some_and(|(expires, accept)| expires > now && accept)
    }

    pub fn queue_upload(&mut self, path: PathBuf, document_url: String, now: Instant) {
        self.upload = Some((now + GUARD_TTL, path, document_url));
    }

    pub fn take_upload(&mut self, document_url: &str, now: Instant) -> Option<PathBuf> {
        let (expires, path, queued_for) = self.upload.take()?;
        let same_document = without_fragment(&queued_for) == without_fragment(document_url);
        (expires > now && same_document && path.is_file()).then_some(path)
    }

    pub fn record(&mut self, event: String) {
        if self.events.len() < MAX_GUARD_EVENTS {
            self.events.push(event);
        }
    }

    pub fn drain(&mut self) -> Vec<String> {
        std::mem::take(&mut self.events)
    }

    pub fn clear(&mut self) {
        self.confirm = None;
        self.upload = None;
    }
}

pub fn upload_page_allowed(url: &str) -> bool {
    url.trim().to_ascii_lowercase().starts_with(HTTPS_SCHEME)
}

fn without_fragment(url: &str) -> &str {
    url.split(FRAGMENT).next().unwrap_or_default()
}
