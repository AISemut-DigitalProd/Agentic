use std::fs;
use std::future::Future;
use std::path::{Path, PathBuf};
use std::pin::Pin;

use serde::{Deserialize, Serialize};

use super::spec::HookEvent;
use crate::checkpoint::unix_seconds;
use crate::settings::write_private;

pub const ALLOWLIST_FILENAME: &str = "shell-hooks-allowlist.json";

pub type ConsentFuture<'a> = Pin<Box<dyn Future<Output = bool> + Send + 'a>>;

pub trait ConsentPort: Send + Sync {
    fn approve(&self, event: HookEvent, command: &str) -> ConsentFuture<'_>;
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
struct Allowlist {
    approvals: Vec<Approval>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Approval {
    event: String,
    command: String,
    approved_at: u64,
}

pub struct ConsentStore {
    path: PathBuf,
}

impl ConsentStore {
    pub fn new(home: &Path) -> Self {
        Self {
            path: home.join(ALLOWLIST_FILENAME),
        }
    }

    fn load(&self) -> Allowlist {
        fs::read(&self.path)
            .ok()
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
            .unwrap_or_default()
    }

    pub fn is_approved(&self, event: HookEvent, command: &str) -> bool {
        self.load()
            .approvals
            .iter()
            .any(|entry| entry.event == event.as_str() && entry.command == command)
    }

    pub fn record(&self, event: HookEvent, command: &str) -> std::io::Result<()> {
        let mut allowlist = self.load();
        allowlist
            .approvals
            .retain(|entry| !(entry.event == event.as_str() && entry.command == command));
        allowlist.approvals.push(Approval {
            event: event.as_str().to_string(),
            command: command.to_string(),
            approved_at: unix_seconds(),
        });
        write_private(&self.path, &serde_json::to_string_pretty(&allowlist)?)
    }

    pub fn revoke(&self, command: &str) -> usize {
        let mut allowlist = self.load();
        let before = allowlist.approvals.len();
        allowlist.approvals.retain(|entry| entry.command != command);
        let removed = before - allowlist.approvals.len();
        if removed > 0
            && let Ok(text) = serde_json::to_string_pretty(&allowlist)
        {
            let _ = write_private(&self.path, &text);
        }
        removed
    }
}
