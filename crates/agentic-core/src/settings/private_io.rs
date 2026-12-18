use std::fs::{self, DirBuilder, OpenOptions, Permissions};
use std::io::{self, Write};
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt, PermissionsExt};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

const PRIVATE_FILE_MODE: u32 = 0o600;
const PRIVATE_DIR_MODE: u32 = 0o700;
const TEMP_PREFIX: &str = ".agentic-";
const TEMP_SUFFIX: &str = ".tmp";
const BROKEN_PREFIX: &str = "broken-";

pub fn write_private(path: &Path, contents: &str) -> io::Result<()> {
    let parent = path.parent().ok_or(io::ErrorKind::InvalidInput)?;
    let nonce = getrandom::u64().map_err(|error| io::Error::other(error.to_string()))?;
    let temporary = parent.join(format!("{TEMP_PREFIX}{nonce:016x}{TEMP_SUFFIX}"));
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(PRIVATE_FILE_MODE)
        .open(&temporary)?;
    let result = file
        .write_all(contents.as_bytes())
        .and_then(|()| file.sync_all())
        .and_then(|()| fs::rename(&temporary, path));
    if result.is_err() {
        fs::remove_file(&temporary).ok();
    }
    result
}

pub fn create_private_dir(dir: &Path) -> io::Result<()> {
    DirBuilder::new()
        .recursive(true)
        .mode(PRIVATE_DIR_MODE)
        .create(dir)
}

pub fn harden_private_dir(dir: &Path) {
    if create_private_dir(dir).is_err() {
        return;
    }
    fs::set_permissions(dir, Permissions::from_mode(PRIVATE_DIR_MODE)).ok();
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let is_file = entry.file_type().is_ok_and(|kind| kind.is_file());
        if is_file {
            fs::set_permissions(entry.path(), Permissions::from_mode(PRIVATE_FILE_MODE)).ok();
        }
    }
}

pub fn keep_broken_copy(path: &Path, text: &str) -> Option<PathBuf> {
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_secs())
        .unwrap_or_default();
    let stem = path.file_stem()?.to_string_lossy();
    let extension = path.extension()?.to_string_lossy();
    let backup = path.with_file_name(format!("{stem}.{BROKEN_PREFIX}{stamp}.{extension}"));
    write_private(&backup, text).ok()?;
    Some(backup)
}
