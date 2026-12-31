use std::path::{Path, PathBuf};

use super::store::ProjectTrust;
use crate::context_files::load_project_block;
use crate::files::HINT_FILENAME;

pub const PROJECT_HOOKS_FILE: &str = ".agentic/shell-hooks.json";
pub const PROJECT_COMMANDS_DIR: &str = ".agentic/commands";
pub const PROJECT_MCP_FILE: &str = ".mcp.json";

#[derive(Debug, Clone)]
pub struct ProjectGate {
    folder: PathBuf,
    trusted: bool,
}

impl ProjectGate {
    pub fn resolve(trust: &ProjectTrust, folder: &Path) -> Self {
        Self {
            trusted: trust.is_trusted(folder),
            folder: folder.to_path_buf(),
        }
    }

    pub fn is_trusted(&self) -> bool {
        self.trusted
    }

    pub fn context_block(&self) -> Option<String> {
        self.trusted.then(|| load_project_block(&self.folder))?
    }

    pub fn hooks_file(&self) -> Option<PathBuf> {
        let file = self.folder.join(PROJECT_HOOKS_FILE);
        (self.trusted && file.is_file()).then_some(file)
    }

    pub fn commands_dir(&self) -> Option<PathBuf> {
        let dir = self.folder.join(PROJECT_COMMANDS_DIR);
        (self.trusted && dir.is_dir()).then_some(dir)
    }

    pub fn mcp_file(&self) -> Option<PathBuf> {
        let file = self.folder.join(PROJECT_MCP_FILE);
        (self.trusted && file.is_file()).then_some(file)
    }

    pub fn skipped_items(&self) -> Vec<&'static str> {
        if self.trusted {
            return Vec::new();
        }
        [HINT_FILENAME, PROJECT_HOOKS_FILE, PROJECT_MCP_FILE]
            .into_iter()
            .filter(|item| self.folder.join(item).is_file())
            .collect()
    }

    pub fn notice(&self) -> Option<String> {
        let skipped = self.skipped_items();
        if skipped.is_empty() {
            return None;
        }
        Some(format!(
            "Skipped untrusted project files ({}) in {}. Run `agentic trust {}` to load them.",
            skipped.join(", "),
            self.folder.display(),
            self.folder.display()
        ))
    }
}
