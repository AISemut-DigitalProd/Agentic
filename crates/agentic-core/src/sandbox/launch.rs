use std::env;
use std::path::{Path, PathBuf};

use super::config::{Origin, SandboxConfig};
use super::probe::bwrap_available;
use super::wrap::{WrapSpec, wrap_argv};
use crate::settings::AppPaths;

const HOME_ENV: &str = "HOME";

pub struct LaunchEnv {
    pub bwrap_available: bool,
    pub home: Option<PathBuf>,
    pub hidden: Vec<PathBuf>,
}

impl LaunchEnv {
    pub fn detect() -> Self {
        let paths = AppPaths::from_env();
        Self {
            bwrap_available: bwrap_available(),
            home: env::var_os(HOME_ENV).map(PathBuf::from),
            hidden: vec![paths.data_dir, paths.config_dir],
        }
    }
}

pub fn launch_argv(
    argv: Vec<String>,
    origin: Origin,
    config: SandboxConfig,
    cwd: &Path,
    launch_env: &LaunchEnv,
) -> Result<Vec<String>, String> {
    if !config.resolve(origin, launch_env.bwrap_available)? {
        return Ok(argv);
    }
    let spec = WrapSpec {
        cwd: cwd.to_path_buf(),
        writable: Vec::new(),
        home: launch_env.home.clone(),
        hidden: launch_env.hidden.clone(),
        network: config.network,
    };
    Ok(wrap_argv(&argv, &spec))
}
