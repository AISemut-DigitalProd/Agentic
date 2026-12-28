use std::future::Future;
use std::sync::{Arc, Mutex, PoisonError};

use tokio::runtime::Handle;
use tokio::task::AbortHandle;

#[derive(Clone, Default)]
pub struct InFlightRequests {
    handles: Arc<Mutex<Vec<AbortHandle>>>,
}

impl InFlightRequests {
    pub fn spawn<F>(&self, runtime: &Handle, request: F)
    where
        F: Future<Output = ()> + Send + 'static,
    {
        let handle = runtime.spawn(request).abort_handle();
        let mut handles = self.handles.lock().unwrap_or_else(PoisonError::into_inner);
        handles.retain(|pending| !pending.is_finished());
        handles.push(handle);
    }

    pub fn abort_all(&self) {
        let mut handles = self.handles.lock().unwrap_or_else(PoisonError::into_inner);
        for handle in handles.drain(..) {
            handle.abort();
        }
    }
}
