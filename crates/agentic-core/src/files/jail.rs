use std::fs;
use std::io::ErrorKind;
use std::path::{Component, Path, PathBuf};

const OUTSIDE_WORKSPACE: &str = "Access denied: path is outside the AISemut_Agentic workspace.";
const MUST_STAY_INSIDE: &str = "Access denied: path must stay inside the workspace.";
const SYMLINK_IN_WORKSPACE: &str =
    "Access denied: symbolic links are unsupported in the workspace.";

pub fn resolve_under(base: &Path, raw: &str) -> Result<PathBuf, String> {
    fs::create_dir_all(base).map_err(|error| error.to_string())?;
    let root = base.canonicalize().map_err(|error| error.to_string())?;
    let requested = Path::new(raw.trim());
    let relative = if requested.is_absolute() {
        requested
            .strip_prefix(base)
            .or_else(|_| requested.strip_prefix(&root))
            .map_err(|_| OUTSIDE_WORKSPACE.to_string())?
    } else {
        requested
    };
    let mut path = root;
    for component in relative.components() {
        match component {
            Component::Normal(segment) => path.push(segment),
            Component::CurDir => continue,
            _ => return Err(MUST_STAY_INSIDE.into()),
        }
        reject_symlink(&path, SYMLINK_IN_WORKSPACE)?;
    }
    Ok(path)
}

pub(super) fn reject_symlink(path: &Path, message: &str) -> Result<(), String> {
    match fs::symlink_metadata(path) {
        Ok(metadata) if metadata.file_type().is_symlink() => Err(message.into()),
        Ok(_) => Ok(()),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error.to_string()),
    }
}
