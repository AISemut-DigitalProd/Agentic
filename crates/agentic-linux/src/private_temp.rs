use std::fs::DirBuilder;
use std::os::unix::fs::DirBuilderExt;
use std::path::{Path, PathBuf};

pub const PRIVATE_DIR_MODE: u32 = 0o700;

pub fn create_private_dir(prefix: &str) -> Result<PathBuf, String> {
    let nonce = getrandom::u64().map_err(|error| error.to_string())?;
    let root = std::env::temp_dir()
        .canonicalize()
        .map_err(|error| error.to_string())?;
    let path = root.join(format!("{prefix}{nonce:016x}"));
    DirBuilder::new()
        .mode(PRIVATE_DIR_MODE)
        .create(&path)
        .map_err(|error| error.to_string())?;
    Ok(path)
}

pub fn remove_file_and_private_parent(path: &Path, prefix: &str) {
    let _ = std::fs::remove_file(path);
    let private_parent = path.parent().filter(|parent| {
        parent
            .file_name()
            .and_then(|name| name.to_str())
            .is_some_and(|name| name.starts_with(prefix))
    });
    if let Some(parent) = private_parent {
        let _ = std::fs::remove_dir_all(parent);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::PermissionsExt;

    #[test]
    fn directory_is_private_and_unique() {
        let first = create_private_dir("agentic-test-").unwrap();
        let second = create_private_dir("agentic-test-").unwrap();
        assert_ne!(first, second);
        for dir in [&first, &second] {
            let mode = std::fs::metadata(dir).unwrap().permissions().mode();
            assert_eq!(mode & 0o777, PRIVATE_DIR_MODE);
            std::fs::remove_dir_all(dir).unwrap();
        }
    }

    #[test]
    fn name_carries_prefix() {
        let dir = create_private_dir("agentic-test-").unwrap();
        let name = dir.file_name().unwrap().to_string_lossy().into_owned();
        assert!(name.starts_with("agentic-test-"));
        std::fs::remove_dir_all(dir).unwrap();
    }
}
