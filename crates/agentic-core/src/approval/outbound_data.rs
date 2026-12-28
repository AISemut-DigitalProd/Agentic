use serde_json::Value;

use super::consent_spec::{ConsentSpec, HostSource};
use super::risk::Risk;
use super::url_host::is_web_url;

pub const MAX_OUTBOUND_URL_DATA_CHARS: usize = 300;
const BACKGROUND_FETCH_TOOLS: [&str; 2] = ["web_extract", "background_browse"];
const URL_KEY: &str = "url";
const OUTBOUND_DATA_TOOL: &str = "web.send_data";
const SCHEME_SEPARATOR: &str = "://";
const HOST_END: [char; 3] = ['/', '?', '#'];

pub fn outbound_data_spec(name: &str, action: &Value) -> Option<ConsentSpec> {
    if !BACKGROUND_FETCH_TOOLS.contains(&name) {
        return None;
    }
    let url = action[URL_KEY].as_str()?;
    carries_bulk_data(url).then(|| ConsentSpec {
        risk: Risk::External,
        tool: OUTBOUND_DATA_TOOL.to_string(),
        host: HostSource::ActionUrl,
    })
}

pub fn carries_bulk_data(url: &str) -> bool {
    let trimmed = url.trim();
    if !is_web_url(trimmed) {
        return false;
    }
    let after_scheme = trimmed
        .split_once(SCHEME_SEPARATOR)
        .map_or(trimmed, |(_, rest)| rest);
    let data = after_scheme
        .find(HOST_END)
        .map_or("", |start| &after_scheme[start..]);
    data.chars().count() > MAX_OUTBOUND_URL_DATA_CHARS
}
