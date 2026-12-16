use std::collections::HashMap;
use std::sync::Arc;

use reqwest::{Client, redirect};
use serde_json::Value;
use tokio::sync::Mutex;

use super::http_session::HttpSession;
use super::server::McpServer;

pub struct HttpPool {
    client: Client,
    sessions: Mutex<HashMap<String, Arc<HttpSession>>>,
}

impl Default for HttpPool {
    fn default() -> Self {
        let client = Client::builder()
            .redirect(redirect::Policy::none())
            .build()
            .unwrap_or_default();
        Self::new(client)
    }
}

impl HttpPool {
    pub fn new(client: Client) -> Self {
        Self {
            client,
            sessions: Mutex::new(HashMap::new()),
        }
    }

    pub async fn session(&self, server: &McpServer) -> Arc<HttpSession> {
        let mut sessions = self.sessions.lock().await;
        if let Some(existing) = sessions.get(&server.name)
            && existing.server == *server
        {
            return existing.clone();
        }
        let session = Arc::new(HttpSession::new(server.clone(), self.client.clone()));
        sessions.insert(server.name.clone(), session.clone());
        session
    }

    pub async fn call(
        &self,
        server: &McpServer,
        method: &str,
        params: Value,
        bearer: Option<&str>,
    ) -> Result<Value, String> {
        self.session(server)
            .await
            .call(method, params, bearer)
            .await
    }

    pub async fn forget(&self, name: &str) {
        self.sessions.lock().await.remove(name);
    }
}
