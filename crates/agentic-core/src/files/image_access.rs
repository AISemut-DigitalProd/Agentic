use std::path::{Path, PathBuf};

use super::workspace::FileTools;

const PATH_REQUIRED: &str = "Path is required.";
const NO_HOME: &str = "Home folder is unavailable.";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImageTarget {
    pub path: PathBuf,
    pub trusted: bool,
}

impl FileTools {
    pub fn resolve_image(&self, raw: &str) -> Result<ImageTarget, String> {
        let raw = raw.trim();
        if raw.is_empty() {
            return Err(PATH_REQUIRED.into());
        }
        let requested = Path::new(raw);
        let candidate = if requested.is_absolute() {
            requested.to_path_buf()
        } else {
            self.roots.first().ok_or(NO_HOME)?.join(requested)
        };
        let path = candidate
            .canonicalize()
            .map_err(|error| format!("Cannot open image {raw}: {error}"))?;
        let trusted = self
            .trusted_image_roots()
            .any(|root| path.starts_with(root));
        Ok(ImageTarget { path, trusted })
    }

    fn trusted_image_roots(&self) -> impl Iterator<Item = PathBuf> + '_ {
        [
            &self.workspace,
            &self.artifacts,
            &self.sessions,
            &self.pictures,
        ]
        .into_iter()
        .filter_map(|root| root.canonicalize().ok())
    }
}
