#![allow(dead_code)]

use std::io;
use std::sync::{Arc, Mutex};

use agentic_core::vault::SecretBackend;

const UNAVAILABLE_MESSAGE: &str = "backend unavailable";

#[derive(Clone, Default)]
pub struct MemoryBackend {
    cell: Arc<Mutex<Option<String>>>,
    unavailable: bool,
}

impl MemoryBackend {
    pub fn unavailable() -> Self {
        Self {
            unavailable: true,
            ..Self::default()
        }
    }

    pub fn contents(text: &str) -> Self {
        let backend = Self::default();
        *backend.cell.lock().unwrap() = Some(text.to_string());
        backend
    }

    pub fn snapshot(&self) -> Option<String> {
        self.cell.lock().unwrap().clone()
    }

    fn guard(&self) -> io::Result<()> {
        if self.unavailable {
            return Err(io::Error::other(UNAVAILABLE_MESSAGE));
        }
        Ok(())
    }
}

impl SecretBackend for MemoryBackend {
    fn read(&self) -> io::Result<Option<String>> {
        self.guard()?;
        Ok(self.snapshot())
    }

    fn write(&self, contents: &str) -> io::Result<()> {
        self.guard()?;
        *self.cell.lock().unwrap() = Some(contents.to_string());
        Ok(())
    }

    fn clear(&self) -> io::Result<()> {
        self.guard()?;
        *self.cell.lock().unwrap() = None;
        Ok(())
    }
}
