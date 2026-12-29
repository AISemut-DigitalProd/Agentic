use serde::{Deserialize, Serialize};

use super::categories::{ALL_CATEGORIES, Category, host_matches};
use crate::approval::{host_of_url, is_web_url};

const PAGE_KEYWORD_THRESHOLD: usize = 2;
const UNPARSEABLE_URL_REASON: &str = "Alamat web tidak dapat dibaca";
const STUDY_ONLY_BLOCKED: [Category; 2] = [Category::Games, Category::SocialMedia];

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct FilterSettings {
    pub blocked_categories: Vec<Category>,
    pub allow_hosts: Vec<String>,
    pub block_hosts: Vec<String>,
    pub block_keywords: Vec<String>,
    pub strict_allow_only: bool,
}

impl Default for FilterSettings {
    fn default() -> Self {
        Self {
            blocked_categories: ALL_CATEGORIES.to_vec(),
            allow_hosts: Vec::new(),
            block_hosts: Vec::new(),
            block_keywords: Vec::new(),
            strict_allow_only: false,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FilterDecision {
    Allow,
    NeedsApproval {
        host: String,
    },
    Block {
        category: Option<Category>,
        reason: String,
    },
}

impl FilterDecision {
    pub fn is_allowed(&self) -> bool {
        matches!(self, Self::Allow)
    }

    fn blocked(category: Option<Category>, reason: String) -> Self {
        Self::Block { category, reason }
    }
}

impl FilterSettings {
    pub fn is_allow_listed(&self, host: &str) -> bool {
        self.allow_hosts
            .iter()
            .any(|entry| host_matches(host, entry))
    }

    fn active_categories(&self, study_only: bool) -> Vec<Category> {
        let mut active = self.blocked_categories.clone();
        if study_only {
            active.extend(STUDY_ONLY_BLOCKED);
        }
        active
    }

    pub fn check_navigation(&self, url: &str, study_only: bool) -> FilterDecision {
        if !is_web_url(url) {
            return FilterDecision::Allow;
        }
        let host = host_of_url(url);
        if host.is_empty() {
            return FilterDecision::blocked(None, UNPARSEABLE_URL_REASON.to_string());
        }
        if self.is_allow_listed(&host) {
            return FilterDecision::Allow;
        }
        if self
            .block_hosts
            .iter()
            .any(|entry| host_matches(&host, entry))
        {
            return FilterDecision::blocked(None, format!("{host} ada di daftar blokir"));
        }
        let category = self
            .active_categories(study_only)
            .into_iter()
            .find(|category| {
                category
                    .hosts()
                    .iter()
                    .any(|entry| host_matches(&host, entry))
            });
        if let Some(category) = category {
            let reason = format!(
                "{host} termasuk kategori yang diblokir: {}",
                category.label()
            );
            return FilterDecision::blocked(Some(category), reason);
        }
        if self.strict_allow_only {
            return FilterDecision::NeedsApproval { host };
        }
        FilterDecision::Allow
    }

    pub fn check_page_text(&self, text: &str, study_only: bool) -> FilterDecision {
        let lower = text.to_ascii_lowercase();
        let custom = self
            .block_keywords
            .iter()
            .map(|word| word.trim().to_ascii_lowercase())
            .find(|word| !word.is_empty() && lower.contains(word));
        if let Some(word) = custom {
            return FilterDecision::blocked(
                None,
                format!("halaman memuat kata yang diblokir: {word}"),
            );
        }
        let category = self
            .active_categories(study_only)
            .into_iter()
            .find(|category| {
                let hits = category
                    .keywords()
                    .iter()
                    .filter(|word| lower.contains(**word))
                    .count();
                hits >= PAGE_KEYWORD_THRESHOLD
            });
        match category {
            Some(category) => {
                let reason = format!("isi halaman terlihat seperti kategori {}", category.label());
                FilterDecision::blocked(Some(category), reason)
            }
            None => FilterDecision::Allow,
        }
    }
}
