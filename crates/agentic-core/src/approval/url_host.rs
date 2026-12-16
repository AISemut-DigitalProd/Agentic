const WEB_SCHEMES: [&str; 2] = ["http://", "https://"];
const HOST_END: [char; 3] = ['/', '?', '#'];
const USERINFO_END: char = '@';
const PORT_START: char = ':';

pub fn is_web_url(url: &str) -> bool {
    let lower = url.trim().to_ascii_lowercase();
    WEB_SCHEMES.iter().any(|scheme| lower.starts_with(scheme))
}

pub fn host_of_url(url: &str) -> String {
    let trimmed = url.trim();
    let lower = trimmed.to_ascii_lowercase();
    let Some(scheme) = WEB_SCHEMES
        .iter()
        .find(|scheme| lower.starts_with(**scheme))
    else {
        return String::new();
    };
    let rest = &lower[scheme.len()..];
    let authority = rest.split(HOST_END).next().unwrap_or_default();
    let host_port = authority.rsplit(USERINFO_END).next().unwrap_or_default();
    host_port
        .split(PORT_START)
        .next()
        .unwrap_or_default()
        .to_string()
}
