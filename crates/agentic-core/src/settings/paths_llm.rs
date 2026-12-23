use std::path::PathBuf;

use super::paths::AppPaths;

const CACHE_DIR: &str = "cache";
const MODELS_REGISTRY_FILE: &str = "models-dev.json";

impl AppPaths {
    pub fn models_registry_file(&self) -> PathBuf {
        self.data_dir.join(CACHE_DIR).join(MODELS_REGISTRY_FILE)
    }
}
