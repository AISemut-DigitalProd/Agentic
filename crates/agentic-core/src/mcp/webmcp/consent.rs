use std::collections::BTreeMap;
use std::io;
use std::sync::{Mutex, PoisonError};

use crate::approval::{ApprovalStore, host_of_url, valid_host};

pub const REGISTER_TOOL: &str = "webmcp.register";
pub const WEBMCP_FLAG_ENV: &str = "AGENTIC_WEBMCP";
pub const CONSENT_HANDLER: &str = "agenticWebmcp";
pub const SITE_TOOLS_BLOCKED: &str = "WebMCP tools on this site are not allowed";
const FLAG_ON_VALUES: [&str; 4] = ["1", "true", "on", "yes"];
const APP_SCHEME: &str = "tauri:";
const APP_HOST: &str = "tauri.localhost";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Consent {
    Allowed,
    Denied,
    Ask,
}

static SESSION_ANSWERS: Mutex<BTreeMap<String, bool>> = Mutex::new(BTreeMap::new());

pub fn webmcp_flag_on(value: Option<&str>) -> bool {
    value.is_some_and(|text| FLAG_ON_VALUES.contains(&text.trim().to_ascii_lowercase().as_str()))
}

pub fn webmcp_enabled() -> bool {
    webmcp_flag_on(std::env::var(WEBMCP_FLAG_ENV).ok().as_deref())
}

pub fn is_app_page(url: &str) -> bool {
    let lower = url.trim().to_ascii_lowercase();
    lower.starts_with(APP_SCHEME) || host_of_url(&lower) == APP_HOST
}

pub fn site_consent(store: &ApprovalStore, url: &str, enabled: bool) -> Consent {
    if is_app_page(url) {
        return Consent::Allowed;
    }
    let host = host_of_url(url);
    if !enabled || host.is_empty() {
        return Consent::Denied;
    }
    let remembered = store
        .rules()
        .into_iter()
        .find(|rule| rule.tool == REGISTER_TOOL && rule.host == host)
        .map(|rule| rule.allow)
        .or_else(|| session_answer(&host));
    match remembered {
        Some(true) => Consent::Allowed,
        Some(false) => Consent::Denied,
        None => Consent::Ask,
    }
}

pub fn remember_site_consent(store: &ApprovalStore, url: &str, allow: bool) -> io::Result<()> {
    let host = host_of_url(url);
    if valid_host(&host) {
        return store.remember(REGISTER_TOOL, &host, allow);
    }
    SESSION_ANSWERS
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .insert(host, allow);
    Ok(())
}

pub fn consent_js(allow: bool) -> String {
    format!("window.__agenticWebMCP && window.__agenticWebMCP.consent({allow});")
}

fn session_answer(host: &str) -> Option<bool> {
    SESSION_ANSWERS
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .get(host)
        .copied()
}
