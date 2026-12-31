use std::path::PathBuf;

use super::paths::AppPaths;

const PERMISSIONS_FILE: &str = "permissions.json";
const COMMANDS_DIR: &str = "commands";
const PROJECT_TRUST_FILE: &str = "project-trust.json";

impl AppPaths {
    pub fn permissions_file(&self) -> PathBuf {
        self.data_dir.join(PERMISSIONS_FILE)
    }

    pub fn project_trust_file(&self) -> PathBuf {
        self.data_dir.join(PROJECT_TRUST_FILE)
    }

    pub fn commands_dir(&self) -> PathBuf {
        self.data_dir.join(COMMANDS_DIR)
    }
}
