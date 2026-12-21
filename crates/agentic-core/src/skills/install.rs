use std::path::PathBuf;

use serde_json::Value;

use super::library::SkillLibrary;
use crate::approval::is_web_url;
use crate::net::{FetchPolicy, fetch_text};

const GITHUB_PREFIX: &str = "https://github.com/";
const RAW_PREFIX: &str = "https://raw.githubusercontent.com/";
const BLOB_SEGMENT: &str = "/blob/";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InstallReport {
    pub log: String,
    pub observation: String,
}

pub fn raw_skill_url(url: &str) -> String {
    let url = url.trim();
    if url.starts_with(GITHUB_PREFIX) && url.contains(BLOB_SEGMENT) {
        return url
            .replacen(GITHUB_PREFIX, RAW_PREFIX, 1)
            .replacen(BLOB_SEGMENT, "/", 1);
    }
    url.to_string()
}

impl SkillLibrary {
    pub async fn install_from_url(
        &self,
        name: &str,
        url: &str,
        policy: &FetchPolicy,
    ) -> Result<PathBuf, String> {
        if !is_web_url(url.trim()) {
            return Err("Skill URL must start with http:// or https://".into());
        }
        let fetched = fetch_text(&raw_skill_url(url), policy)
            .await
            .map_err(|error| format!("Failed to download skill: {error}"))?;
        if fetched.body.trim().is_empty() {
            return Err("Skill content from URL is empty".into());
        }
        self.create(name, &fetched.body)
    }

    pub async fn install_action(&self, action: &Value, policy: &FetchPolicy) -> InstallReport {
        let name = action["name"].as_str().unwrap_or_default();
        let url = action["url"].as_str().filter(|url| !url.trim().is_empty());
        let content = action["content"]
            .as_str()
            .or_else(|| action["body"].as_str());
        let result = match (url, content) {
            (Some(url), _) => self.install_from_url(name, url, policy).await,
            (None, Some(body)) => self.create(name, body),
            (None, None) => Err("Provide 'url' or 'content' for install_skill".into()),
        };
        install_report(name, result)
    }
}

fn install_report(name: &str, result: Result<PathBuf, String>) -> InstallReport {
    match result {
        Ok(path) => {
            let path = path.display();
            InstallReport {
                log: crate::ui_text::render(
                    crate::ui_text::SKILL_INSTALL_LOG,
                    &[("name", name), ("path", &path.to_string())],
                ),
                observation: format!("Skill '{name}' installed to {path}."),
            }
        }
        Err(error) => InstallReport {
            log: crate::ui_text::render(
                crate::ui_text::SKILL_INSTALL_FAILED_LOG,
                &[("name", name), ("error", &error)],
            ),
            observation: format!("Failed to install skill '{name}': {error}"),
        },
    }
}
