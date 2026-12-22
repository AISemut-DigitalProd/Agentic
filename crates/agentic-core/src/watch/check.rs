use std::sync::Arc;

use super::extract::select_text;
use super::ports::{BrowserCheckPort, LightFetchPort};
use super::spec::WatchSpec;

const BLOCKED_MARKERS: [&str; 5] = [
    "enable javascript",
    "captcha",
    "access denied",
    "please log in",
    "sign in to continue",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CheckSource {
    Light,
    Browser,
}

#[derive(Debug, Clone, PartialEq)]
pub struct WatchResult {
    pub value: String,
    pub triggered: bool,
    pub source: CheckSource,
}

#[derive(Clone)]
pub struct WatchChecker {
    light: Arc<dyn LightFetchPort>,
    browser: Option<Arc<dyn BrowserCheckPort>>,
}

impl WatchChecker {
    pub fn new(light: Arc<dyn LightFetchPort>, browser: Option<Arc<dyn BrowserCheckPort>>) -> Self {
        Self { light, browser }
    }

    pub fn check(&self, spec: &WatchSpec) -> Result<WatchResult, String> {
        let selector = spec.target.selector();
        let (value, source) = match self.light_value(&spec.url, &selector) {
            Some(value) => (value, CheckSource::Light),
            None => (
                self.browser_value(&spec.url, &selector)?,
                CheckSource::Browser,
            ),
        };
        let triggered = spec.condition.is_met(&value, spec.last_value.as_deref());
        Ok(WatchResult {
            value,
            triggered,
            source,
        })
    }

    fn light_value(&self, url: &str, selector: &str) -> Option<String> {
        let body = self.light.fetch(url).ok()?;
        if looks_blocked(&body) {
            return None;
        }
        select_text(&body, selector)
    }

    fn browser_value(&self, url: &str, selector: &str) -> Result<String, String> {
        let browser = self.browser.as_ref().ok_or(NO_BROWSER_FALLBACK)?;
        let text = browser.read_target(url, selector)?;
        let trimmed = text.trim();
        if trimmed.is_empty() {
            return Err(EMPTY_TARGET.into());
        }
        Ok(trimmed.to_string())
    }
}

pub const NO_BROWSER_FALLBACK: &str =
    "Page needs a browser to read and no browser check is available.";
pub const EMPTY_TARGET: &str = "The watched element was empty or not found.";

fn looks_blocked(body: &str) -> bool {
    let lowered = body.to_lowercase();
    lowered.trim().is_empty()
        || BLOCKED_MARKERS
            .iter()
            .any(|marker| lowered.contains(marker))
}
