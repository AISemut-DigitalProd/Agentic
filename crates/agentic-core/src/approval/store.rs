use std::io;
use std::path::PathBuf;
use std::sync::Mutex;

use serde::{Deserialize, Serialize};

use super::hosts::{cacheable, can_remember};
use super::risk::Risk;
use crate::settings::write_private;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Need {
    Auto,
    Ask,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Rule {
    pub tool: String,
    pub host: String,
    pub allow: bool,
}

#[derive(Default, Serialize, Deserialize)]
struct RuleFile {
    rules: Vec<Rule>,
}

static RULE_UPDATE: Mutex<()> = Mutex::new(());

#[derive(Debug, Clone, Default)]
pub struct ApprovalStore {
    path: Option<PathBuf>,
}

impl ApprovalStore {
    pub fn at(path: PathBuf) -> Self {
        Self { path: Some(path) }
    }

    pub fn rules(&self) -> Vec<Rule> {
        let Some(path) = &self.path else {
            return Vec::new();
        };
        let file: RuleFile = std::fs::read_to_string(path)
            .ok()
            .and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or_default();
        file.rules
            .into_iter()
            .filter(|rule| cacheable(&rule.tool, &rule.host))
            .collect()
    }

    pub fn denies(&self, tool: &str, host: &str) -> bool {
        self.rules()
            .iter()
            .any(|rule| !rule.allow && rule.tool == tool && rule.host == host)
    }

    pub fn need(&self, risk: Risk, tool: &str, host: &str) -> Need {
        if risk == Risk::Read {
            return Need::Auto;
        }
        let granted = !self.denies(tool, host)
            && can_remember(risk, tool, host)
            && self
                .rules()
                .iter()
                .any(|rule| rule.allow && rule.tool == tool && rule.host == host);
        if granted { Need::Auto } else { Need::Ask }
    }

    pub fn remember(&self, tool: &str, host: &str, allow: bool) -> io::Result<()> {
        if !cacheable(tool, host) {
            return Err(io::ErrorKind::InvalidInput.into());
        }
        self.update(tool, host, Some(allow))
    }

    pub fn remove(&self, tool: &str, host: &str) -> io::Result<()> {
        self.update(tool, host, None)
    }

    pub fn forget_all(&self) -> io::Result<()> {
        let Some(path) = &self.path else {
            return Err(io::ErrorKind::Unsupported.into());
        };
        let _guard = RULE_UPDATE
            .lock()
            .map_err(|_| io::Error::other("Permission store lock poisoned"))?;
        match std::fs::remove_file(path) {
            Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
            _ => Ok(()),
        }
    }

    fn update(&self, tool: &str, host: &str, allow: Option<bool>) -> io::Result<()> {
        let Some(path) = &self.path else {
            return Err(io::ErrorKind::Unsupported.into());
        };
        let _guard = RULE_UPDATE
            .lock()
            .map_err(|_| io::Error::other("Permission store lock poisoned"))?;
        let mut rules = self.rules();
        rules.retain(|rule| !(rule.tool == tool && rule.host == host));
        if let Some(allow) = allow {
            rules.push(Rule {
                tool: tool.to_string(),
                host: host.to_string(),
                allow,
            });
        }
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let text = serde_json::to_string_pretty(&RuleFile { rules }).map_err(io::Error::other)?;
        write_private(path, &text)
    }
}
