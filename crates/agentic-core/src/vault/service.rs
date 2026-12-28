use std::env;
use std::io;

use super::backend::SecretBackend;
use super::file::FileBackend;
use super::generation;
use super::keyring_backend::KeyringBackend;
use crate::settings::{AppPaths, Secrets};

pub const BACKEND_ENV: &str = "AGENTIC_SECRETS_BACKEND";
pub const FILE_BACKEND_VALUE: &str = "file";

pub struct Vault {
    primary: Option<Box<dyn SecretBackend>>,
    file: Box<dyn SecretBackend>,
}

impl Vault {
    pub fn new(primary: Option<Box<dyn SecretBackend>>, file: Box<dyn SecretBackend>) -> Self {
        Self { primary, file }
    }

    pub fn for_paths(paths: &AppPaths) -> Self {
        let file = Box::new(FileBackend::new(paths.secrets_file()));
        let primary: Option<Box<dyn SecretBackend>> = if uses_real_keyring(paths) {
            Some(Box::new(KeyringBackend::new()))
        } else {
            None
        };
        Self::new(primary, file)
    }

    pub fn load(&self) -> Secrets {
        let Some(primary) = &self.primary else {
            return self.read_file().unwrap_or_default();
        };
        let Ok(stored) = primary.read() else {
            return self.read_file().unwrap_or_default();
        };
        let mut secrets = parse(stored.as_deref()).unwrap_or_default();
        let Some(pending) = self.read_file() else {
            return secrets;
        };
        secrets.absorb(&pending);
        self.save(&secrets).ok();
        secrets
    }

    pub fn erase(&self) -> io::Result<()> {
        generation::bump();
        if let Some(primary) = &self.primary {
            primary.clear()?;
        }
        self.file.clear()
    }

    pub fn save(&self, secrets: &Secrets) -> io::Result<()> {
        generation::bump();
        let text = serde_json::to_string_pretty(secrets).map_err(io::Error::other)?;
        let Some(primary) = &self.primary else {
            return self.file.write(&text);
        };
        if primary.write(&text).is_err() {
            return self.file.write(&text);
        }
        self.file.clear()
    }
}

fn parse(text: Option<&str>) -> Option<Secrets> {
    serde_json::from_str(text?).ok()
}

pub(crate) fn keyring_allowed() -> bool {
    !env::var(BACKEND_ENV).is_ok_and(|value| value == FILE_BACKEND_VALUE)
}

fn uses_real_keyring(paths: &AppPaths) -> bool {
    keyring_allowed() && *paths == AppPaths::from_env()
}

impl Vault {
    pub fn holds_plaintext(&self) -> bool {
        self.file.read().ok().flatten().is_some()
    }

    fn read_file(&self) -> Option<Secrets> {
        let text = self.file.read().ok().flatten()?;
        parse(Some(&text))
    }
}
