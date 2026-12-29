use std::collections::HashMap;
use std::fs;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, SystemTime};

const RACY_WINDOW: Duration = Duration::from_secs(2);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Stamp {
    modified: SystemTime,
    len: u64,
    inode: u64,
}

impl Stamp {
    fn of(path: &Path) -> Option<Self> {
        let metadata = fs::metadata(path).ok()?;
        Some(Self {
            modified: metadata.modified().ok()?,
            len: metadata.len(),
            inode: metadata.ino(),
        })
    }

    fn settled(&self) -> bool {
        SystemTime::now()
            .duration_since(self.modified)
            .is_ok_and(|age| age >= RACY_WINDOW)
    }
}

pub struct FileCache<T> {
    entries: Mutex<HashMap<PathBuf, (Stamp, T)>>,
}

impl<T: Clone> FileCache<T> {
    pub fn new() -> Self {
        Self {
            entries: Mutex::new(HashMap::new()),
        }
    }

    pub fn get_or_load(&self, path: &Path, load: impl FnOnce() -> T) -> T {
        let Some(stamp) = Stamp::of(path) else {
            self.forget(path);
            return load();
        };
        if let Some(value) = self.cached(path, &stamp) {
            return value;
        }
        let value = load();
        if stamp.settled() && Stamp::of(path) == Some(stamp) {
            self.lock()
                .insert(path.to_path_buf(), (stamp, value.clone()));
        }
        value
    }

    pub fn forget(&self, path: &Path) {
        self.lock().remove(path);
    }

    fn cached(&self, path: &Path, stamp: &Stamp) -> Option<T> {
        let entries = self.lock();
        let (cached_stamp, value) = entries.get(path)?;
        (cached_stamp == stamp).then(|| value.clone())
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, HashMap<PathBuf, (Stamp, T)>> {
        self.entries.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl<T: Clone> Default for FileCache<T> {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;
    use std::fs::{self, File};
    use std::time::SystemTime;

    use super::*;

    fn age_file(path: &Path) {
        let old = SystemTime::now() - Duration::from_secs(60);
        File::options()
            .write(true)
            .open(path)
            .unwrap()
            .set_modified(old)
            .unwrap();
    }

    #[test]
    fn settled_file_is_loaded_once() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("a.json");
        fs::write(&path, "1").unwrap();
        age_file(&path);
        let cache = FileCache::new();
        let loads = Cell::new(0);
        for _ in 0..3 {
            cache.get_or_load(&path, || loads.set(loads.get() + 1));
        }
        assert_eq!(loads.get(), 1);
    }

    #[test]
    fn fresh_file_is_never_trusted() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("a.json");
        fs::write(&path, "1").unwrap();
        let cache = FileCache::new();
        let loads = Cell::new(0);
        for _ in 0..3 {
            cache.get_or_load(&path, || loads.set(loads.get() + 1));
        }
        assert_eq!(loads.get(), 3);
    }

    #[test]
    fn changed_file_is_reloaded() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("a.json");
        fs::write(&path, "1").unwrap();
        age_file(&path);
        let cache = FileCache::new();
        let read = || fs::read_to_string(&path).unwrap();
        assert_eq!(cache.get_or_load(&path, read), "1");
        fs::write(&path, "22").unwrap();
        age_file(&path);
        assert_eq!(cache.get_or_load(&path, read), "22");
    }

    #[test]
    fn missing_file_is_always_loaded() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("gone.json");
        let cache = FileCache::new();
        assert_eq!(cache.get_or_load(&path, || 7), 7);
        assert_eq!(cache.get_or_load(&path, || 8), 8);
    }
}
