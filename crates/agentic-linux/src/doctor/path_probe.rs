use std::env;
use std::ffi::OsString;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use agentic_core::doctor::CommandProbe;

const VERSION_FLAG: &str = "--version";
const EXECUTE_BITS: u32 = 0o111;

pub struct PathCommandProbe {
    directories: Vec<PathBuf>,
}

impl PathCommandProbe {
    pub fn from_env() -> Self {
        Self::from_path_value(&env::var_os("PATH").unwrap_or_default())
    }

    pub fn from_path_value(value: &OsString) -> Self {
        Self {
            directories: env::split_paths(value).collect(),
        }
    }

    fn find(&self, program: &str) -> Option<PathBuf> {
        self.directories
            .iter()
            .map(|directory| directory.join(program))
            .find(|candidate| is_executable(candidate))
    }
}

fn is_executable(path: &Path) -> bool {
    path.metadata()
        .is_ok_and(|meta| meta.is_file() && meta.permissions().mode() & EXECUTE_BITS != 0)
}

impl CommandProbe for PathCommandProbe {
    fn locate(&self, program: &str) -> Option<String> {
        Some(self.find(program)?.to_string_lossy().into_owned())
    }

    fn version(&self, program: &str) -> Option<String> {
        let binary = self.find(program)?;
        let output = Command::new(binary)
            .arg(VERSION_FLAG)
            .stdin(Stdio::null())
            .stderr(Stdio::null())
            .output()
            .ok()?;
        if !output.status.success() {
            return None;
        }
        let text = String::from_utf8_lossy(&output.stdout);
        let line = text.lines().next()?.trim();
        (!line.is_empty()).then(|| line.to_string())
    }
}
