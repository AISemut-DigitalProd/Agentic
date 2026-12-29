use url::Url;

const WEB_SCHEMES: [&str; 2] = ["http", "https"];
const STRIPPED_BY_BROWSERS: [char; 3] = ['\t', '\n', '\r'];
const SCHEME_SEPARATOR: &str = "://";
const FQDN_DOT: char = '.';

pub fn is_web_url(url: &str) -> bool {
    let normalized = browser_normalized(url).to_ascii_lowercase();
    WEB_SCHEMES
        .iter()
        .any(|scheme| normalized.starts_with(&format!("{scheme}{SCHEME_SEPARATOR}")))
}

pub fn parse_web_url(url: &str) -> Option<Url> {
    let parsed = Url::parse(&browser_normalized(url)).ok()?;
    WEB_SCHEMES.contains(&parsed.scheme()).then_some(parsed)
}

pub fn host_of_url(url: &str) -> String {
    parse_web_url(url)
        .and_then(|parsed| parsed.host_str().map(normalized_host))
        .unwrap_or_default()
}

pub fn normalized_host(host: &str) -> String {
    host.trim_end_matches(FQDN_DOT).to_ascii_lowercase()
}

fn browser_normalized(url: &str) -> String {
    url.trim()
        .chars()
        .filter(|character| !STRIPPED_BY_BROWSERS.contains(character))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn backslash_userinfo_resolves_to_the_real_host() {
        assert_eq!(host_of_url("http://evil.com\\@page.com/"), "evil.com");
    }

    #[test]
    fn trailing_dot_and_embedded_tab_are_normalized() {
        assert_eq!(host_of_url("http://blocked.com./"), "blocked.com");
        assert_eq!(host_of_url("http://bl\tocked.com/"), "blocked.com");
    }

    #[test]
    fn userinfo_and_port_are_dropped() {
        assert_eq!(
            host_of_url("https://user:pw@Example.COM:8443/x"),
            "example.com"
        );
    }

    #[test]
    fn non_web_and_malformed_urls_have_no_host() {
        assert_eq!(host_of_url("file:///etc/passwd"), "");
        assert_eq!(host_of_url("http://"), "");
        assert!(is_web_url("ht\ttp://example.com"));
    }
}
