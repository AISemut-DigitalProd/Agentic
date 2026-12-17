use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Component, Path, PathBuf};

pub const DOWNLOADS_FOLDER: &str = "Downloads";
pub const EXPORT_PATH_RELATIVE: &str = "export_download path must be relative to the workspace.";
const DEFAULT_STEM: &str = "page";
const DEFAULT_DOWNLOAD: &str = "download";
const SLUG_FILL: char = '-';

pub fn artifact_stem(raw: &str, stamp: u64) -> String {
    let slug: String = raw
        .chars()
        .map(|c| {
            if c.is_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                SLUG_FILL
            }
        })
        .collect();
    let slug = slug.trim_matches(SLUG_FILL);
    let slug = if slug.is_empty() { DEFAULT_STEM } else { slug };
    format!("{slug}-{stamp}")
}

pub fn safe_download_name(raw: &str) -> String {
    let base = Path::new(raw)
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default();
    let cleaned: String = base
        .chars()
        .map(|c| {
            if c.is_control() || matches!(c, '/' | '\\' | ':') {
                '_'
            } else {
                c
            }
        })
        .collect();
    if cleaned.trim().is_empty() {
        DEFAULT_DOWNLOAD.into()
    } else {
        cleaned
    }
}

pub fn unique_download_path(dir: &Path, name: &str) -> PathBuf {
    let stem = Path::new(name)
        .file_stem()
        .map(|stem| stem.to_string_lossy().into_owned())
        .unwrap_or_else(|| DEFAULT_DOWNLOAD.into());
    let extension = Path::new(name)
        .extension()
        .map(|ext| format!(".{}", ext.to_string_lossy()))
        .unwrap_or_default();
    let mut path = dir.join(name);
    let mut copy = 1;
    while path.exists() {
        path = dir.join(format!("{stem} ({copy}){extension}"));
        copy += 1;
    }
    path
}

pub fn export_download(workspace: &Path, downloads: &Path, raw: &str, name: &str) -> String {
    let relative = Path::new(raw);
    let escapes = relative
        .components()
        .any(|part| !matches!(part, Component::Normal(_) | Component::CurDir));
    if raw.trim().is_empty() || escapes {
        return EXPORT_PATH_RELATIVE.into();
    }
    let file = workspace.join(relative);
    let bytes = match fs::read(&file) {
        Ok(bytes) => bytes,
        Err(error) => return format!("Failed to export {raw}: {error}"),
    };
    let chosen = if name.trim().is_empty() { raw } else { name };
    let name = safe_download_name(chosen);
    match save_new(downloads, &name, &bytes) {
        Ok(saved) => format!("Exported to Downloads: {}", saved.display()),
        Err(error) => format!("Failed to export {raw}: {error}"),
    }
}

fn save_new(dir: &Path, name: &str, bytes: &[u8]) -> std::io::Result<PathBuf> {
    fs::create_dir_all(dir)?;
    let path = unique_download_path(dir, name);
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&path)?;
    file.write_all(bytes)?;
    Ok(path)
}
