use std::fs::{self, DirBuilder};
use std::os::unix::fs::DirBuilderExt;
use std::path::PathBuf;

const SCRATCH_PREFIX: &str = "agentic-helper-";
const PRIVATE_DIR_MODE: u32 = 0o700;

pub struct Scratch(pub PathBuf);

impl Scratch {
    pub fn new() -> Result<Self, String> {
        let nonce = getrandom::u64().map_err(|error| error.to_string())?;
        let root = std::env::temp_dir()
            .canonicalize()
            .map_err(|error| error.to_string())?;
        let path = root.join(format!("{SCRATCH_PREFIX}{nonce:016x}"));
        DirBuilder::new()
            .mode(PRIVATE_DIR_MODE)
            .create(&path)
            .map_err(|error| error.to_string())?;
        Ok(Self(path))
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
