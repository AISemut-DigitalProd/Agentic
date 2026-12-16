use std::sync::{Arc, Mutex, PoisonError};

use super::token::OAuthToken;
use crate::settings::{AppPaths, load_secrets, save_secrets};

const SECRET_PREFIX: &str = "mcp:";

#[derive(Debug, Clone)]
pub struct TokenStore {
    paths: AppPaths,
    lock: Arc<Mutex<()>>,
}

impl TokenStore {
    pub fn new(paths: AppPaths) -> Self {
        Self {
            paths,
            lock: Arc::default(),
        }
    }

    pub fn load(&self, server: &str) -> Option<OAuthToken> {
        let secrets = load_secrets(&self.paths);
        serde_json::from_str(secrets.get(&secret_key(server))?).ok()
    }

    pub fn bearer(&self, server: &str) -> Option<String> {
        self.load(server).map(|token| token.access_token)
    }

    pub fn has_token(&self, server: &str) -> bool {
        self.load(server).is_some()
    }

    pub fn save(&self, server: &str, token: &OAuthToken) -> Result<(), String> {
        let text = serde_json::to_string(token).map_err(|error| error.to_string())?;
        self.update(server, text)
    }

    pub fn remove(&self, server: &str) -> Result<(), String> {
        self.update(server, String::new())
    }

    fn update(&self, server: &str, value: String) -> Result<(), String> {
        let _guard = self.lock.lock().unwrap_or_else(PoisonError::into_inner);
        let mut secrets = load_secrets(&self.paths);
        secrets.set(secret_key(server), value);
        save_secrets(&self.paths, &secrets).map_err(|error| error.to_string())
    }
}

fn secret_key(server: &str) -> String {
    format!("{SECRET_PREFIX}{server}")
}
