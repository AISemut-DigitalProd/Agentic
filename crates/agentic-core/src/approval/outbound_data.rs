use serde_json::Value;

use super::consent_spec::{ConsentSpec, HostSource};
use super::risk::Risk;
use super::url_host::{is_web_url, normalized_host, parse_web_url};

pub const MAX_OUTBOUND_URL_DATA_CHARS: usize = 300;
const BACKGROUND_FETCH_TOOLS: [&str; 2] = ["web_extract", "background_browse"];
const URL_KEY: &str = "url";
const OUTBOUND_DATA_TOOL: &str = "web.send_data";
const REGISTRABLE_LABELS: usize = 2;
const LABEL_SEPARATOR: char = '.';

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
    if !is_web_url(url) {
        return false;
    }
    let Some(parsed) = parse_web_url(url) else {
        return true;
    };
    let host = parsed.host_str().map(normalized_host).unwrap_or_default();
    let data_chars = subdomain_chars(&host)
        + parsed.username().chars().count()
        + parsed
            .password()
            .map_or(0, |password| password.chars().count())
        + parsed.path().chars().count()
        + parsed.query().map_or(0, |query| query.chars().count())
        + parsed
            .fragment()
            .map_or(0, |fragment| fragment.chars().count());
    data_chars > MAX_OUTBOUND_URL_DATA_CHARS
}

fn subdomain_chars(host: &str) -> usize {
    let labels: Vec<&str> = host.split(LABEL_SEPARATOR).collect();
    let extra = labels.len().saturating_sub(REGISTRABLE_LABELS);
    labels[..extra]
        .iter()
        .map(|label| label.chars().count())
        .sum()
}
