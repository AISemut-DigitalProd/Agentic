use std::env;

const INHERITED_ENV_NAMES: [&str; 14] = [
    "HOME",
    "LOGNAME",
    "USER",
    "SHELL",
    "TERM",
    "LANG",
    "LC_ALL",
    "TMPDIR",
    "XDG_RUNTIME_DIR",
    "XDG_CONFIG_HOME",
    "XDG_DATA_HOME",
    "XDG_CACHE_HOME",
    "DISPLAY",
    "WAYLAND_DISPLAY",
];
const APP_ENV_PREFIX: &str = "AGENTIC_";

pub fn inherited_child_env() -> Vec<(String, String)> {
    INHERITED_ENV_NAMES
        .iter()
        .filter_map(|name| env::var(name).ok().map(|value| (name.to_string(), value)))
        .collect()
}

pub fn app_env_names() -> Vec<String> {
    env::vars_os()
        .filter_map(|(name, _)| name.into_string().ok())
        .filter(|name| name.starts_with(APP_ENV_PREFIX))
        .collect()
}
