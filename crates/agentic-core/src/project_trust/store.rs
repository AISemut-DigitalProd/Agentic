use std::io;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::settings::{AppPaths, write_private};

#[derive(Default, Serialize, Deserialize)]
struct TrustFile {
    folders: Vec<PathBuf>,
}

#[derive(Debug, Clone, Default)]
pub struct ProjectTrust {
    path: Option<PathBuf>,
    always_trusted_root: Option<PathBuf>,
}

impl ProjectTrust {
    pub fn for_paths(paths: &AppPaths) -> Self {
        Self {
            path: Some(paths.project_trust_file()),
            always_trusted_root: Some(canonical(&paths.data_dir)),
        }
    }

    pub fn is_trusted(&self, folder: &Path) -> bool {
        let folder = canonical(folder);
        if self
            .always_trusted_root
            .as_ref()
            .is_some_and(|root| folder.starts_with(root))
        {
            return true;
        }
        self.load().folders.contains(&folder)
    }

    pub fn trust(&self, folder: &Path) -> io::Result<PathBuf> {
        let Some(path) = &self.path else {
            return Err(io::ErrorKind::Unsupported.into());
        };
        if !folder.is_dir() {
            return Err(io::ErrorKind::NotFound.into());
        }
        let folder = folder.canonicalize()?;
        let mut file = self.load();
        if !file.folders.contains(&folder) {
            file.folders.push(folder.clone());
        }
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let text = serde_json::to_string_pretty(&file).map_err(io::Error::other)?;
        write_private(path, &text)?;
        Ok(folder)
    }

    fn load(&self) -> TrustFile {
        self.path
            .as_ref()
            .and_then(|path| std::fs::read_to_string(path).ok())
            .and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or_default()
    }
}

fn canonical(folder: &Path) -> PathBuf {
    folder
        .canonicalize()
        .unwrap_or_else(|_| folder.to_path_buf())
}
