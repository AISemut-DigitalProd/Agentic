use std::time::{SystemTime, UNIX_EPOCH};

use serde_json::Value;

pub struct Reply {
    pub status: u16,
    pub reason: &'static str,
    pub body: Value,
    pub stream: bool,
}

pub fn reply(status: u16, reason: &'static str, body: Value) -> Reply {
    Reply {
        status,
        reason,
        body,
        stream: false,
    }
}

pub fn unix_seconds() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_secs())
        .unwrap_or_default()
}
