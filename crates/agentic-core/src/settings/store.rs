use std::fs::{self, OpenOptions, Permissions};
use std::io::{self, Write};
use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
use std::path::Path;

use super::agent_settings::AgentSettings;
use super::paths::AppPaths;
use super::secrets::{Secrets, secret_key_for};

pub const API_KEY_ENV: &str = "AGENTIC_API_KEY";
const SECRETS_MODE: u32 = 0o600;

pub fn load_settings(paths: &AppPaths) -> AgentSettings {
    let mut settings: AgentSettings = read_json(&paths.settings_file()).unwrap_or_default();
    let secrets = load_secrets(paths);
    let env_key = std::env::var(API_KEY_ENV)
        .ok()
        .filter(|key| !key.is_empty());
    fill_missing_keys(&mut settings, &secrets, env_key);
    settings
}

pub fn load_secrets(paths: &AppPaths) -> Secrets {
    read_json(&paths.secrets_file()).unwrap_or_default()
}

pub fn fill_missing_keys(settings: &mut AgentSettings, secrets: &Secrets, env_key: Option<String>) {
    for model in settings.models.iter_mut().filter(|m| m.api_key.is_empty()) {
        if let Some(stored) = secrets.get(&secret_key_for(model)) {
            model.api_key = stored.to_string();
        } else if let Some(env_key) = &env_key {
            model.api_key = env_key.clone();
        }
    }
}

pub fn save_settings(paths: &AppPaths, settings: &AgentSettings) -> io::Result<()> {
    fs::create_dir_all(&paths.data_dir)?;
    let mut secrets: Secrets = read_json(&paths.secrets_file()).unwrap_or_default();
    let mut public = settings.clone();
    for model in &mut public.models {
        secrets.set(secret_key_for(model), std::mem::take(&mut model.api_key));
    }
    fs::write(paths.settings_file(), to_pretty_json(&public)?)?;
    write_private(&paths.secrets_file(), &to_pretty_json(&secrets)?)
}

pub fn save_secrets(paths: &AppPaths, secrets: &Secrets) -> io::Result<()> {
    fs::create_dir_all(&paths.data_dir)?;
    write_private(&paths.secrets_file(), &to_pretty_json(secrets)?)
}

pub(crate) fn write_private(path: &Path, contents: &str) -> io::Result<()> {
    let mut file = OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .mode(SECRETS_MODE)
        .open(path)?;
    fs::set_permissions(path, Permissions::from_mode(SECRETS_MODE))?;
    file.write_all(contents.as_bytes())
}

fn read_json<T: serde::de::DeserializeOwned>(path: &Path) -> Option<T> {
    let text = fs::read_to_string(path).ok()?;
    serde_json::from_str(&text).ok()
}

fn to_pretty_json<T: serde::Serialize>(value: &T) -> io::Result<String> {
    serde_json::to_string_pretty(value).map_err(io::Error::other)
}
