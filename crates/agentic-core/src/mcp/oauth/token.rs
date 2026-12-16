use std::fmt;
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use serde_json::Value;

const DEFAULT_EXPIRES_IN: u64 = 3600;
const REDACTED: &str = "[REDACTED]";

#[derive(Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct OAuthToken {
    pub access_token: String,
    #[serde(default)]
    pub refresh_token: String,
    #[serde(default)]
    pub token_endpoint: String,
    #[serde(default)]
    pub client_id: String,
    #[serde(default)]
    pub expires_at: u64,
}

impl OAuthToken {
    pub fn from_response(
        body: &Value,
        token_endpoint: &str,
        client_id: &str,
        previous_refresh: &str,
    ) -> Result<Self, String> {
        let access = body["access_token"].as_str().ok_or("no access_token")?;
        let refresh = body["refresh_token"]
            .as_str()
            .filter(|token| !token.is_empty())
            .unwrap_or(previous_refresh);
        let expires_in = body["expires_in"].as_u64().unwrap_or(DEFAULT_EXPIRES_IN);
        Ok(Self {
            access_token: access.to_string(),
            refresh_token: refresh.to_string(),
            token_endpoint: token_endpoint.to_string(),
            client_id: client_id.to_string(),
            expires_at: now_secs() + expires_in,
        })
    }

    pub fn can_refresh(&self) -> bool {
        !self.refresh_token.is_empty()
            && !self.token_endpoint.is_empty()
            && !self.client_id.is_empty()
    }
}

impl fmt::Debug for OAuthToken {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("OAuthToken")
            .field("access_token", &REDACTED)
            .field("refresh_token", &REDACTED)
            .field("token_endpoint", &self.token_endpoint)
            .field("client_id", &self.client_id)
            .field("expires_at", &self.expires_at)
            .finish()
    }
}

fn now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_secs())
        .unwrap_or_default()
}
