use std::fs;
use std::io;
use std::path::Path;

use super::agent_settings::AgentSettings;
use super::paths::AppPaths;
use super::private_io::{create_private_dir, keep_broken_copy, write_private};
use super::secrets::{Secrets, secret_key_for};

pub const API_KEY_ENV: &str = "AGENTIC_API_KEY";

pub fn load_settings(paths: &AppPaths) -> AgentSettings {
    let mut settings = read_settings_file(&paths.settings_file());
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
    create_private_dir(&paths.data_dir)?;
    let mut secrets: Secrets = read_json(&paths.secrets_file()).unwrap_or_default();
    let mut public = settings.clone();
    for model in &mut public.models {
        secrets.set(secret_key_for(model), std::mem::take(&mut model.api_key));
    }
    write_private(&paths.settings_file(), &to_pretty_json(&public)?)?;
    write_private(&paths.secrets_file(), &to_pretty_json(&secrets)?)
}

pub fn save_secrets(paths: &AppPaths, secrets: &Secrets) -> io::Result<()> {
    create_private_dir(&paths.data_dir)?;
    write_private(&paths.secrets_file(), &to_pretty_json(secrets)?)
}

fn read_settings_file(path: &Path) -> AgentSettings {
    let Ok(text) = fs::read_to_string(path) else {
        return AgentSettings::default();
    };
    serde_json::from_str(&text).unwrap_or_else(|_| {
        keep_broken_copy(path, &text);
        AgentSettings::default()
    })
}

fn read_json<T: serde::de::DeserializeOwned>(path: &Path) -> Option<T> {
    let text = fs::read_to_string(path).ok()?;
    serde_json::from_str(&text).ok()
}

fn to_pretty_json<T: serde::Serialize>(value: &T) -> io::Result<String> {
    serde_json::to_string_pretty(value).map_err(io::Error::other)
}
