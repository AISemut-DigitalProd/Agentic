use std::future::Future;
use std::sync::mpsc::Sender;

use agentic_core::agent::{CompletionEvent, Observation};

pub fn send_when_ready<F>(sender: Sender<CompletionEvent>, work: F)
where
    F: Future<Output = Observation> + Send + 'static,
{
    tauri::async_runtime::spawn(async move {
        let observation = work.await;
        let _ = sender.send(CompletionEvent::Observation(observation));
    });
}
