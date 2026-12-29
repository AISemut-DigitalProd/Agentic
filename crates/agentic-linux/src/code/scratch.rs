use std::fs;
use std::path::PathBuf;

use crate::private_temp::create_private_dir;

const SCRATCH_PREFIX: &str = "agentic-helper-";

pub struct Scratch(pub PathBuf);

impl Scratch {
    pub fn new() -> Result<Self, String> {
        create_private_dir(SCRATCH_PREFIX).map(Self)
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
