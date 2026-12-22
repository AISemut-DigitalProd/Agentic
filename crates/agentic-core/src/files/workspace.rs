use std::fs;
use std::path::{Path, PathBuf};

use super::file_state::FileStateGuard;
use super::jail::resolve_under;
use super::pictures::pictures_dir;
use super::roots::{allowed_roots_from, resolve_in_roots};
use crate::settings::AppPaths;

const ARTIFACTS_PREFIX: &str = "artifacts/";
const DEFAULT_SESSION: &str = "default";
const SESSION_ID_CHARS: usize = 96;
const INVALID_WORKSPACE: &str = "Invalid workspace directory.";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileTools {
    pub workspace: PathBuf,
    pub artifacts: PathBuf,
    pub sessions: PathBuf,
    pub roots: Vec<PathBuf>,
    pub pictures: PathBuf,
    pub file_state: FileStateGuard,
}

impl FileTools {
    pub fn new(paths: &AppPaths, home: &Path) -> Self {
        Self {
            workspace: paths.workspace_dir(),
            artifacts: paths.artifacts_dir(),
            sessions: paths.workspaces_dir(),
            roots: allowed_roots_from(home),
            pictures: pictures_dir(home),
            file_state: FileStateGuard::default(),
        }
    }

    pub fn resolve_workspace(&self, raw: &str) -> Result<PathBuf, String> {
        let trimmed = raw.trim();
        match trimmed.strip_prefix(ARTIFACTS_PREFIX) {
            Some(rest) => resolve_under(&self.artifacts, rest),
            None => resolve_under(&self.workspace, trimmed),
        }
    }

    pub fn resolve_allowed(&self, raw: &str) -> Result<PathBuf, String> {
        resolve_in_roots(&self.roots, raw)
    }

    pub fn helpers_dir(&self) -> PathBuf {
        let helpers = self.workspace.join("pyhelpers");
        let _ = fs::create_dir_all(&helpers);
        helpers
    }

    pub fn session_dir(&self, session_id: &str) -> Result<PathBuf, String> {
        let dir = self.sessions.join(clean_session_id(session_id));
        fs::create_dir_all(&dir).map_err(|error| error.to_string())?;
        for path in [&self.sessions, &dir] {
            let metadata = fs::symlink_metadata(path).map_err(|error| error.to_string())?;
            if !metadata.is_dir() {
                return Err(INVALID_WORKSPACE.into());
            }
        }
        dir.canonicalize().map_err(|error| error.to_string())
    }
}

pub fn clean_session_id(session_id: &str) -> String {
    let cleaned: String = session_id
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                '-'
            }
        })
        .take(SESSION_ID_CHARS)
        .collect();
    if cleaned.trim_matches('-').is_empty() {
        DEFAULT_SESSION.to_string()
    } else {
        cleaned
    }
}
