use std::fs;
use std::path::PathBuf;

use super::jail::resolve_under;
use super::workspace::FileTools;

const NOT_A_FILE: &str = "Not a readable file: ";
const PATH_REQUIRED: &str = "Path is required.";

impl FileTools {
    pub fn resolve_document(&self, raw: &str) -> Result<PathBuf, String> {
        let raw = raw.trim();
        if raw.is_empty() {
            return Err(PATH_REQUIRED.into());
        }
        [self.resolve_workspace(raw), self.resolve_allowed(raw)]
            .into_iter()
            .flatten()
            .find(|path| path.is_file())
            .ok_or_else(|| format!("{NOT_A_FILE}{raw}"))
    }

    pub fn save_artifact_bytes(&self, file_name: &str, bytes: &[u8]) -> Result<PathBuf, String> {
        let path = resolve_under(&self.artifacts, file_name)?;
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(|error| error.to_string())?;
        }
        fs::write(&path, bytes).map_err(|error| error.to_string())?;
        Ok(path)
    }
}
