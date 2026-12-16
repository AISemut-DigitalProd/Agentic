use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use reqwest::{Client, RequestBuilder, StatusCode};
use serde_json::Value;
use tokio::sync::Mutex;

use super::endpoint::{transport_url, valid_header};
use super::http_body::{parse_rpc_text, read_body};
use super::rpc::{INITIALIZE, INITIALIZED, initialize_params, into_result, notification, request};
use super::server::McpServer;

pub const SESSION_HEADER: &str = "Mcp-Session-Id";
pub const OAUTH_REQUIRED_PREFIX: &str = "OAUTH_REQUIRED:";
pub const HTTP_TIMEOUT: Duration = Duration::from_secs(120);
const ACCEPT: &str = "application/json, text/event-stream";
const INVALID_HEADER: &str = "Invalid MCP request header";

pub struct HttpSession {
    pub(super) server: McpServer,
    client: Client,
    session_id: Mutex<Option<Option<String>>>,
    next_id: AtomicU64,
}

impl HttpSession {
    pub fn new(server: McpServer, client: Client) -> Self {
        Self {
            server,
            client,
            session_id: Mutex::new(None),
            next_id: AtomicU64::new(1),
        }
    }

    pub async fn session_id(&self) -> Option<String> {
        self.session_id.lock().await.clone().flatten()
    }

    pub async fn call(
        &self,
        method: &str,
        params: Value,
        bearer: Option<&str>,
    ) -> Result<Value, String> {
        let mut slot = self.session_id.lock().await;
        if slot.is_none() {
            *slot = Some(self.initialize(bearer).await?);
        }
        let current = slot.clone().flatten();
        let (status, message) = self
            .post(method, &params, bearer, current.as_deref())
            .await?;
        if status == StatusCode::NOT_FOUND && current.is_some() {
            *slot = Some(self.initialize(bearer).await?);
            let renewed = slot.clone().flatten();
            let (status, message) = self
                .post(method, &params, bearer, renewed.as_deref())
                .await?;
            return self.outcome(status, message);
        }
        self.outcome(status, message)
    }

    async fn initialize(&self, bearer: Option<&str>) -> Result<Option<String>, String> {
        let id = self.next_id.fetch_add(1, Ordering::SeqCst);
        let body = request(id, INITIALIZE, &initialize_params());
        let response = self.send(&body, bearer, None)?.send().await;
        let response = response.map_err(|error| error.to_string())?;
        let status = response.status();
        let session = response
            .headers()
            .get(SESSION_HEADER)
            .and_then(|value| value.to_str().ok())
            .map(str::to_string);
        let message = parse_rpc_text(&read_body(response).await?, id);
        self.outcome(status, message)?;
        let ack = self.send(&notification(INITIALIZED), bearer, session.as_deref())?;
        ack.send().await.map_err(|error| error.to_string())?;
        Ok(session)
    }

    async fn post(
        &self,
        method: &str,
        params: &Value,
        bearer: Option<&str>,
        session: Option<&str>,
    ) -> Result<(StatusCode, Value), String> {
        let id = self.next_id.fetch_add(1, Ordering::SeqCst);
        let builder = self.send(&request(id, method, params), bearer, session)?;
        let response = builder.send().await.map_err(|error| error.to_string())?;
        let status = response.status();
        Ok((status, parse_rpc_text(&read_body(response).await?, id)))
    }

    fn send(
        &self,
        body: &Value,
        bearer: Option<&str>,
        session: Option<&str>,
    ) -> Result<RequestBuilder, String> {
        let url = transport_url(self.server.url.as_deref().ok_or("no url")?)?;
        let mut builder = self
            .client
            .post(url)
            .timeout(HTTP_TIMEOUT)
            .header("Accept", ACCEPT)
            .json(body);
        let has_auth = self
            .server
            .headers
            .keys()
            .any(|key| key.eq_ignore_ascii_case("authorization"));
        if let (false, Some(token)) = (has_auth, bearer) {
            builder = builder.bearer_auth(token);
        }
        for (key, value) in &self.server.headers {
            if !valid_header(key, value) {
                return Err(INVALID_HEADER.into());
            }
            builder = builder.header(key, value);
        }
        if let Some(session) = session {
            builder = builder.header(SESSION_HEADER, session);
        }
        Ok(builder)
    }

    fn outcome(&self, status: StatusCode, message: Value) -> Result<Value, String> {
        if matches!(status.as_u16(), 401 | 403) {
            return Err(format!("{OAUTH_REQUIRED_PREFIX}{}", self.server.name));
        }
        if let Some(error) = message["error"].as_str() {
            let description = message["error_description"].as_str().unwrap_or(error);
            return Err(description.to_string());
        }
        if status.is_client_error() || status.is_server_error() {
            let detail = message["error"]["message"]
                .as_str()
                .or_else(|| message["raw"].as_str())
                .unwrap_or("error");
            return Err(format!("HTTP {}: {detail}", status.as_u16()));
        }
        into_result(message)
    }
}
