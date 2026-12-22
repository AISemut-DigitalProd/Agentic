use std::io;
use std::path::PathBuf;
use std::sync::Mutex;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::hosts::valid_host;
use super::risk::{Risk, account_action_risky};
use super::url_host::{host_of_url, is_web_url};
use crate::settings::write_private;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AccountPolicy {
    Standard,
    AlwaysAsk,
    StrictWrite,
}

#[derive(Default, Serialize, Deserialize)]
struct SiteFile {
    sites: Vec<String>,
}

static SITE_UPDATE: Mutex<()> = Mutex::new(());

#[derive(Debug, Clone, Default)]
pub struct AccountSites {
    path: Option<PathBuf>,
}

impl AccountSites {
    pub fn at(path: PathBuf) -> Self {
        Self { path: Some(path) }
    }

    pub fn sites(&self) -> Vec<String> {
        let Some(path) = &self.path else {
            return Vec::new();
        };
        let file: SiteFile = std::fs::read_to_string(path)
            .ok()
            .and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or_default();
        file.sites
            .into_iter()
            .filter(|site| valid_host(site))
            .collect()
    }

    pub fn is_listed(&self, host: &str) -> bool {
        let host = normalize_site(host);
        self.sites().iter().any(|site| covers(site, &host))
    }

    pub fn policy(&self, host: &str, risk: Risk) -> AccountPolicy {
        let sites = self.sites();
        let host = normalize_site(host);
        let listed = sites.iter().any(|site| covers(site, &host));
        match risk {
            Risk::External if listed => AccountPolicy::AlwaysAsk,
            Risk::Write if !listed && !sites.is_empty() && valid_host(&host) => {
                AccountPolicy::StrictWrite
            }
            _ => AccountPolicy::Standard,
        }
    }

    pub fn escalate(&self, risk: Risk, host: &str, action: &Value) -> Risk {
        if risk == Risk::Write && account_action_risky(action) && self.is_listed(host) {
            Risk::External
        } else {
            risk
        }
    }

    pub fn add(&self, site: &str) -> io::Result<()> {
        let site = normalize_site(site);
        if !valid_host(&site) {
            return Err(io::ErrorKind::InvalidInput.into());
        }
        self.update(|sites| {
            if !sites.contains(&site) {
                sites.push(site);
            }
        })
    }

    pub fn remove(&self, site: &str) -> io::Result<()> {
        let site = normalize_site(site);
        self.update(|sites| sites.retain(|existing| *existing != site))
    }

    fn update(&self, change: impl FnOnce(&mut Vec<String>)) -> io::Result<()> {
        let Some(path) = &self.path else {
            return Err(io::ErrorKind::Unsupported.into());
        };
        let _guard = SITE_UPDATE
            .lock()
            .map_err(|_| io::Error::other("Account site lock poisoned"))?;
        let mut sites = self.sites();
        change(&mut sites);
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let text = serde_json::to_string_pretty(&SiteFile { sites }).map_err(io::Error::other)?;
        write_private(path, &text)
    }
}

pub fn normalize_site(input: &str) -> String {
    let trimmed = input.trim();
    if is_web_url(trimmed) {
        return host_of_url(trimmed);
    }
    trimmed.trim_end_matches('/').to_ascii_lowercase()
}

fn covers(site: &str, host: &str) -> bool {
    host == site
        || host
            .strip_suffix(site)
            .is_some_and(|prefix| prefix.ends_with('.'))
}
