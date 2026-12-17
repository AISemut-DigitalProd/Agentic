use std::fs;
use std::path::Path;

use super::roots::{reject_link, resolve_in_roots};
use super::workspace::FileTools;

const DESTINATION_REQUIRED: &str = "Destination 'to' is required.";
const BOTH_REQUIRED: &str = "Both 'from' and 'to' are required.";
const SAME_PATHS: &str = "Source and destination are the same.";
const NOT_A_FOLDER: &str = "Destination exists and is not a folder.";
const FOLDER_OVERWRITE: &str = "Refusing to overwrite a folder; choose a new name.";
const SYMLINK_DENIED: &str = "Access denied: symbolic links are not allowed.";

impl FileTools {
    pub fn organize_files(
        &self,
        action: &str,
        from: &str,
        to: &str,
        overwrite: bool,
    ) -> Result<String, String> {
        let op = action.trim().to_ascii_lowercase();
        match op.as_str() {
            "mkdir" => self.make_folder(to, overwrite),
            "move" | "rename" | "copy" => self.relocate(&op, from, to, overwrite),
            other => Err(format!(
                "Unknown organize action '{other}' (move|copy|rename|mkdir)."
            )),
        }
    }

    fn make_folder(&self, to: &str, overwrite: bool) -> Result<String, String> {
        if to.trim().is_empty() {
            return Err(DESTINATION_REQUIRED.into());
        }
        let target = resolve_in_roots(&self.roots, to)?;
        if target.exists() {
            if !overwrite {
                return Err(exists_message(&target));
            }
            if !target.is_dir() {
                return Err(NOT_A_FOLDER.into());
            }
            return Ok(format!("Folder already exists: {}", target.display()));
        }
        fs::create_dir_all(&target).map_err(|error| format!("mkdir failed: {error}"))?;
        Ok(format!("Created folder {}", target.display()))
    }

    fn relocate(&self, op: &str, from: &str, to: &str, overwrite: bool) -> Result<String, String> {
        if from.trim().is_empty() || to.trim().is_empty() {
            return Err(BOTH_REQUIRED.into());
        }
        let source = resolve_in_roots(&self.roots, from)?;
        let dest = resolve_in_roots(&self.roots, to)?;
        if source == dest {
            return Err(SAME_PATHS.into());
        }
        let meta = fs::symlink_metadata(&source)
            .map_err(|error| format!("Source is not available: {error}"))?;
        if meta.file_type().is_symlink() {
            return Err(SYMLINK_DENIED.into());
        }
        clear_destination(&dest, overwrite)?;
        if let Some(parent) = dest.parent() {
            fs::create_dir_all(parent).map_err(|error| error.to_string())?;
        }
        if op == "copy" {
            copy_entry(&source, &dest)?;
            return Ok(format!("Copied {} to {}", source.display(), dest.display()));
        }
        fs::rename(&source, &dest).map_err(|error| format!("Move failed: {error}"))?;
        Ok(format!("Moved {} to {}", source.display(), dest.display()))
    }
}

fn clear_destination(dest: &Path, overwrite: bool) -> Result<(), String> {
    if !dest.exists() {
        return Ok(());
    }
    if !overwrite {
        return Err(exists_message(dest));
    }
    if dest.is_dir() {
        return Err(FOLDER_OVERWRITE.into());
    }
    fs::remove_file(dest).map_err(|error| format!("Failed to replace {}: {error}", dest.display()))
}

fn exists_message(target: &Path) -> String {
    format!(
        "Destination exists (pass overwrite:true): {}",
        target.display()
    )
}

fn copy_entry(source: &Path, dest: &Path) -> Result<(), String> {
    reject_link(source)?;
    let meta = fs::symlink_metadata(source).map_err(|error| error.to_string())?;
    if !meta.is_dir() {
        return fs::copy(source, dest)
            .map(|_| ())
            .map_err(|error| error.to_string());
    }
    fs::create_dir_all(dest).map_err(|error| error.to_string())?;
    let entries = fs::read_dir(source).map_err(|error| error.to_string())?;
    for entry in entries.flatten() {
        copy_entry(&entry.path(), &dest.join(entry.file_name()))?;
    }
    Ok(())
}
