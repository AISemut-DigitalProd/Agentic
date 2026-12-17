use std::path::{Component, Path, PathBuf};

use super::jail::reject_symlink;

const USER_FOLDERS: [&str; 3] = ["Desktop", "Documents", "Downloads"];
const PATH_REQUIRED: &str = "Path is required.";
const PARENT_DENIED: &str = "Access denied: '..' is not allowed.";
const NO_ROOTS: &str = "No allowed folders (Home, Desktop, Documents, Downloads) are available.";
const OUTSIDE_ROOTS: &str =
    "Access denied: path must stay inside Home, Desktop, Documents or Downloads.";
const UNSAFE_COMPONENT: &str = "Access denied: unsafe path component.";
const SYMLINK_DENIED: &str = "Access denied: symbolic links are not allowed.";
const ESCAPES_ROOT: &str = "Access denied: path escapes the allowed folder.";

pub fn allowed_roots_from(home: &Path) -> Vec<PathBuf> {
    let folders = USER_FOLDERS.iter().map(|folder| home.join(folder));
    std::iter::once(home.to_path_buf())
        .chain(folders)
        .filter(|candidate| candidate.is_dir())
        .collect()
}

pub fn resolve_in_roots(roots: &[PathBuf], raw: &str) -> Result<PathBuf, String> {
    let raw = raw.trim();
    if raw.is_empty() {
        return Err(PATH_REQUIRED.into());
    }
    let requested = Path::new(raw);
    if requested
        .components()
        .any(|component| matches!(component, Component::ParentDir))
    {
        return Err(PARENT_DENIED.into());
    }
    let home = roots.first().ok_or(NO_ROOTS)?;
    let candidate = if requested.is_absolute() {
        requested.to_path_buf()
    } else {
        home.join(requested)
    };
    let (root, relative) = deepest_root(roots, &candidate).ok_or(OUTSIDE_ROOTS)?;
    let base = root
        .canonicalize()
        .map_err(|error| format!("Cannot resolve {}: {error}", root.display()))?;
    let path = walk_components(&base, relative)?;
    if path.exists() {
        let real = path.canonicalize().map_err(|error| error.to_string())?;
        if !real.starts_with(&base) {
            return Err(ESCAPES_ROOT.into());
        }
    }
    Ok(path)
}

pub(super) fn reject_link(path: &Path) -> Result<(), String> {
    reject_symlink(path, SYMLINK_DENIED)
}

fn deepest_root<'a>(roots: &'a [PathBuf], candidate: &'a Path) -> Option<(&'a Path, &'a Path)> {
    roots
        .iter()
        .filter_map(|root| {
            let relative = candidate.strip_prefix(root).ok()?;
            Some((root.as_path(), relative))
        })
        .max_by_key(|(root, _)| root.components().count())
}

fn walk_components(base: &Path, relative: &Path) -> Result<PathBuf, String> {
    let mut path = base.to_path_buf();
    for component in relative.components() {
        match component {
            Component::Normal(segment) => path.push(segment),
            Component::CurDir => continue,
            _ => return Err(UNSAFE_COMPONENT.into()),
        }
        reject_link(&path)?;
    }
    Ok(path)
}
