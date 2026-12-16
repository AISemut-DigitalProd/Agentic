use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};

use serde_json::Value;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::process::{ChildStdin, ChildStdout};
use tokio::sync::{Mutex as AsyncMutex, oneshot};

use super::rpc::{is_server_request, response};
use super::server_requests::ServerRequestHandler;

pub type Pending = Arc<Mutex<HashMap<u64, oneshot::Sender<Value>>>>;
pub type SharedStdin = Arc<AsyncMutex<ChildStdin>>;

pub struct ReaderContext {
    pub stdin: SharedStdin,
    pub pending: Pending,
    pub alive: Arc<AtomicBool>,
    pub handler: Arc<dyn ServerRequestHandler>,
}

pub async fn write_line(stdin: &SharedStdin, message: &Value) -> Result<(), String> {
    let mut line = message.to_string();
    line.push('\n');
    let mut stdin = stdin.lock().await;
    stdin
        .write_all(line.as_bytes())
        .await
        .map_err(|error| error.to_string())?;
    stdin.flush().await.map_err(|error| error.to_string())
}

pub fn spawn_reader(stdout: ChildStdout, context: ReaderContext) {
    tokio::spawn(async move {
        let mut lines = BufReader::new(stdout).lines();
        while let Ok(Some(line)) = lines.next_line().await {
            if let Ok(message) = serde_json::from_str::<Value>(line.trim()) {
                route_message(&context, message);
            }
        }
        context.alive.store(false, Ordering::SeqCst);
        lock(&context.pending).clear();
    });
}

fn route_message(context: &ReaderContext, message: Value) {
    if is_server_request(&message) {
        answer_server_request(context, message);
        return;
    }
    let Some(id) = message["id"].as_u64() else {
        return;
    };
    if let Some(waiter) = lock(&context.pending).remove(&id) {
        let _ = waiter.send(message);
    }
}

fn answer_server_request(context: &ReaderContext, message: Value) {
    let method = message["method"].as_str().unwrap_or_default().to_string();
    let future = context.handler.handle(&method, message["params"].clone());
    let stdin = context.stdin.clone();
    tokio::spawn(async move {
        let reply = response(&message["id"], future.await);
        let _ = write_line(&stdin, &reply).await;
    });
}

pub fn lock<T>(mutex: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}
