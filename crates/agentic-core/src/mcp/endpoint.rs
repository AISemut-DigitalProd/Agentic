use url::{Host, Url};

pub const ENDPOINT_POLICY_ERROR: &str = "MCP endpoints require HTTPS or loopback HTTP";
pub const INVALID_NAME_ERROR: &str = "Invalid MCP server name";
const LOCALHOST: &str = "localhost";

pub fn transport_url(raw: &str) -> Result<Url, String> {
    let url = Url::parse(raw.trim()).map_err(|_| "Invalid MCP endpoint URL".to_string())?;
    let secure = url.scheme() == "https" || (url.scheme() == "http" && is_loopback(&url));
    let clean = url.username().is_empty() && url.password().is_none() && url.fragment().is_none();
    if url.host().is_none() || !clean || !secure {
        return Err(ENDPOINT_POLICY_ERROR.into());
    }
    Ok(url)
}

fn is_loopback(url: &Url) -> bool {
    match url.host() {
        Some(Host::Domain(host)) => host.eq_ignore_ascii_case(LOCALHOST),
        Some(Host::Ipv4(ip)) => ip.is_loopback(),
        Some(Host::Ipv6(ip)) => ip.is_loopback(),
        None => false,
    }
}

pub fn sanitize_name(name: &str) -> Result<String, String> {
    let safe: String = name
        .trim()
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                '-'
            }
        })
        .collect();
    let safe = safe.trim_matches('-').to_lowercase();
    if safe.is_empty() {
        return Err(INVALID_NAME_ERROR.into());
    }
    Ok(safe)
}

pub fn valid_header(name: &str, value: &str) -> bool {
    !name.is_empty()
        && name.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'-')
        && !value.contains(['\r', '\n'])
}
