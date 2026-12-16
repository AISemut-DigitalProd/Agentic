use std::collections::HashMap;
use std::sync::Arc;

use serde_json::Value;
use tokio::sync::Mutex;

use super::server::McpServer;
use super::server_requests::{RejectServerRequests, ServerRequestHandler};
use super::stdio::{REQUEST_TIMEOUT, StdioSession};

struct Entry {
    server: McpServer,
    session: Arc<StdioSession>,
}

pub struct StdioPool {
    entries: Mutex<HashMap<String, Entry>>,
    handler: Arc<dyn ServerRequestHandler>,
}

impl Default for StdioPool {
    fn default() -> Self {
        Self::new(Arc::new(RejectServerRequests))
    }
}

impl StdioPool {
    pub fn new(handler: Arc<dyn ServerRequestHandler>) -> Self {
        Self {
            entries: Mutex::new(HashMap::new()),
            handler,
        }
    }

    pub async fn session(&self, server: &McpServer) -> Result<Arc<StdioSession>, String> {
        let mut entries = self.entries.lock().await;
        if let Some(entry) = entries.get(&server.name)
            && entry.server == *server
            && entry.session.is_alive()
        {
            return Ok(entry.session.clone());
        }
        if let Some(stale) = entries.remove(&server.name) {
            stale.session.kill();
        }
        let session = StdioSession::spawn(server, self.handler.clone()).await?;
        entries.insert(
            server.name.clone(),
            Entry {
                server: server.clone(),
                session: session.clone(),
            },
        );
        Ok(session)
    }

    pub async fn call(
        &self,
        server: &McpServer,
        method: &str,
        params: Value,
    ) -> Result<Value, String> {
        let session = self.session(server).await?;
        session.request(method, params, REQUEST_TIMEOUT).await
    }

    pub async fn shutdown(&self) {
        for (_, entry) in self.entries.lock().await.drain() {
            entry.session.kill();
        }
    }
}
