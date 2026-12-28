use std::fs;

use super::consent::ConsentStore;
use super::registry::ShellHooks;
use super::spec::parse_hooks;
use crate::settings::AppPaths;

pub fn load_shell_hooks(paths: &AppPaths) -> Option<ShellHooks> {
    let text = fs::read_to_string(paths.shell_hooks_file()).ok()?;
    let config = serde_json::from_str(&text).ok()?;
    let specs = parse_hooks(&config);
    if specs.is_empty() {
        return None;
    }
    Some(ShellHooks::new(specs, ConsentStore::new(&paths.config_dir)))
}
