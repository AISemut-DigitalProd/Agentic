use std::path::PathBuf;

pub const FFMPEG: &str = "ffmpeg";
pub const WHISPER_BINARIES: [&str; 2] = ["whisper-cli", "whisper-cpp"];

pub fn path_dirs(path_value: &str) -> Vec<PathBuf> {
    std::env::split_paths(path_value).collect()
}

pub fn find_binary(dirs: &[PathBuf], name: &str) -> Option<PathBuf> {
    dirs.iter()
        .map(|dir| dir.join(name))
        .find(|candidate| candidate.is_file())
}

pub fn find_whisper(dirs: &[PathBuf]) -> Option<PathBuf> {
    WHISPER_BINARIES
        .iter()
        .find_map(|name| find_binary(dirs, name))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_binary_in_directory() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("whisper-cpp"), "").unwrap();
        let dirs = vec![dir.path().to_path_buf()];
        assert!(find_whisper(&dirs).is_some());
        assert!(find_binary(&dirs, FFMPEG).is_none());
    }

    #[test]
    fn prefers_whisper_cli_over_legacy_name() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("whisper-cli"), "").unwrap();
        std::fs::write(dir.path().join("whisper-cpp"), "").unwrap();
        let found = find_whisper(&[dir.path().to_path_buf()]).unwrap();
        assert!(found.ends_with("whisper-cli"));
    }

    #[test]
    fn splits_path_value() {
        let joined = std::env::join_paths(["/a", "/b"]).unwrap();
        assert_eq!(path_dirs(joined.to_str().unwrap()).len(), 2);
    }
}
