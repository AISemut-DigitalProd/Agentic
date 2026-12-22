use std::io;

use keyring::{Entry, Error};

use super::backend::SecretBackend;

pub const KEYRING_SERVICE: &str = "aisemut-agentic";
pub const KEYRING_USER: &str = "secrets";

pub struct KeyringBackend {
    service: String,
    user: String,
}

impl KeyringBackend {
    pub fn new() -> Self {
        Self::named(KEYRING_SERVICE, KEYRING_USER)
    }

    pub fn named(service: &str, user: &str) -> Self {
        Self {
            service: service.to_string(),
            user: user.to_string(),
        }
    }

    fn entry(&self) -> io::Result<Entry> {
        Entry::new(&self.service, &self.user).map_err(to_io_error)
    }
}

impl Default for KeyringBackend {
    fn default() -> Self {
        Self::new()
    }
}

impl SecretBackend for KeyringBackend {
    fn read(&self) -> io::Result<Option<String>> {
        match self.entry()?.get_password() {
            Ok(text) => Ok(Some(text)),
            Err(Error::NoEntry) => Ok(None),
            Err(error) => Err(to_io_error(error)),
        }
    }

    fn write(&self, contents: &str) -> io::Result<()> {
        self.entry()?.set_password(contents).map_err(to_io_error)
    }

    fn clear(&self) -> io::Result<()> {
        match self.entry()?.delete_credential() {
            Ok(()) | Err(Error::NoEntry) => Ok(()),
            Err(error) => Err(to_io_error(error)),
        }
    }
}

fn to_io_error(error: Error) -> io::Error {
    io::Error::other(error.to_string())
}
