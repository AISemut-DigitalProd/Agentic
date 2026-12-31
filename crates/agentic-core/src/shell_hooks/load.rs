use std::fs;
use std::path::Path;

use super::consent::ConsentStore;
use super::registry::ShellHooks;
use super::spec::{HookSpec, parse_hooks};
use crate::settings::AppPaths;

fn read_specs(path: &Path) -> Vec<HookSpec> {
    let Ok(text) = fs::read_to_string(path) else {
        return Vec::new();
    };
    serde_json::from_str(&text)
        .map(|config| parse_hooks(&config))
        .unwrap_or_default()
}

pub fn load_shell_hooks(paths: &AppPaths) -> Option<ShellHooks> {
    load_shell_hooks_with_project(paths, None)
}

pub fn load_shell_hooks_with_project(
    paths: &AppPaths,
    project_file: Option<&Path>,
) -> Option<ShellHooks> {
    let mut specs = read_specs(&paths.shell_hooks_file());
    if let Some(project_file) = project_file {
        specs.extend(read_specs(project_file));
    }
    if specs.is_empty() {
        return None;
    }
    Some(ShellHooks::new(specs, ConsentStore::new(&paths.config_dir)))
}
