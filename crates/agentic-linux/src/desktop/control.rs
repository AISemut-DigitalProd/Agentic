use std::path::Path;

use tokio::sync::{MappedMutexGuard, Mutex, MutexGuard};

use super::session::{RemoteSession, open_session};
use super::token::RestoreTokenStore;

pub struct DesktopControl {
    tokens: RestoreTokenStore,
    live: Mutex<Option<RemoteSession>>,
}

impl DesktopControl {
    pub fn new(data_dir: &Path) -> Self {
        Self {
            tokens: RestoreTokenStore::in_dir(data_dir),
            live: Mutex::new(None),
        }
    }

    pub fn tokens(&self) -> &RestoreTokenStore {
        &self.tokens
    }

    pub async fn session(&self) -> Result<MappedMutexGuard<'_, RemoteSession>, String> {
        let mut live = self.live.lock().await;
        if live.is_none() {
            *live = Some(open_session(&self.tokens).await?);
        }
        Ok(MutexGuard::map(live, |slot| {
            slot.as_mut().expect("desktop session was just opened")
        }))
    }

    pub async fn reset(&self) {
        let closed = self.live.lock().await.take();
        if let Some(remote) = closed {
            let _ = remote.session().close().await;
        }
    }
}
