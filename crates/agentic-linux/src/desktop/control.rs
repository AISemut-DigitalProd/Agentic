use std::path::Path;

use tokio::sync::{MappedMutexGuard, Mutex, MutexGuard};

use super::accessibility::MarkStore;
use super::session::{RemoteSession, ScreenArea, open_session};
use super::token::RestoreTokenStore;

pub struct DesktopControl {
    tokens: RestoreTokenStore,
    live: Mutex<Option<RemoteSession>>,
    marks: MarkStore,
}

impl DesktopControl {
    pub fn new(data_dir: &Path) -> Self {
        Self {
            tokens: RestoreTokenStore::in_dir(data_dir),
            live: Mutex::new(None),
            marks: MarkStore::default(),
        }
    }

    pub fn tokens(&self) -> &RestoreTokenStore {
        &self.tokens
    }

    pub fn marks(&self) -> &MarkStore {
        &self.marks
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

    pub fn live_view(&self) -> (Option<ScreenArea>, Option<(f64, f64)>) {
        match self.live.try_lock() {
            Ok(live) => live
                .as_ref()
                .map(|remote| (Some(remote.area), remote.cursor))
                .unwrap_or_default(),
            Err(_) => (None, None),
        }
    }

    pub async fn reset(&self) {
        let closed = self.live.lock().await.take();
        #[cfg(target_os = "linux")]
        if let Some(remote) = closed {
            let _ = remote.session().close().await;
        }
        #[cfg(not(target_os = "linux"))]
        let _ = closed;
    }
}
