use std::fs::{self, File, OpenOptions};
use std::path::{Path, PathBuf};

const LOCK_SUFFIX: &str = ".lock";

pub(super) struct FileLock {
    _file: File,
}

impl FileLock {
    pub(super) fn acquire(store_path: &Path) -> Result<Self, String> {
        if let Some(parent) = store_path.parent() {
            fs::create_dir_all(parent).map_err(|error| error.to_string())?;
        }
        let file = OpenOptions::new()
            .create(true)
            .truncate(false)
            .write(true)
            .open(lock_path(store_path))
            .map_err(|error| error.to_string())?;
        file.lock().map_err(|error| error.to_string())?;
        Ok(Self { _file: file })
    }
}

fn lock_path(store_path: &Path) -> PathBuf {
    let mut name = store_path.as_os_str().to_owned();
    name.push(LOCK_SUFFIX);
    PathBuf::from(name)
}
