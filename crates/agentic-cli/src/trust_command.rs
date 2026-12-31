use std::path::PathBuf;

use agentic_core::project_trust::ProjectTrust;
use agentic_core::settings::AppPaths;

pub fn run_trust(paths: &AppPaths, path: Option<&str>) -> Result<String, String> {
    let folder = match path {
        Some(path) => PathBuf::from(path),
        None => std::env::current_dir().map_err(|error| error.to_string())?,
    };
    let trusted = ProjectTrust::for_paths(paths)
        .trust(&folder)
        .map_err(|error| format!("cannot trust {}: {error}", folder.display()))?;
    Ok(format!("trusted {}", trusted.display()))
}
