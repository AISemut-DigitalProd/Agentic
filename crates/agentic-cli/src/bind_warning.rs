use std::net::IpAddr;

pub const LOCALHOST_NAME: &str = "localhost";

pub const PLAIN_HTTP_WARNING: &str = "warning: agentic serve speaks plain HTTP and is bound to a non-loopback address, so the API token travels in clear text. Keep it on loopback and reach it through an SSH tunnel, or put a reverse proxy with TLS in front of it.";

pub fn is_loopback_host(host: &str) -> bool {
    let trimmed = host.trim_start_matches('[').trim_end_matches(']');
    if trimmed.eq_ignore_ascii_case(LOCALHOST_NAME) {
        return true;
    }
    trimmed
        .parse::<IpAddr>()
        .is_ok_and(|address| address.to_canonical().is_loopback())
}

pub fn bind_warning(host: &str) -> Option<&'static str> {
    (!is_loopback_host(host)).then_some(PLAIN_HTTP_WARNING)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loopback_hosts_are_recognised() {
        for host in [
            "127.0.0.1",
            "127.1.2.3",
            "::1",
            "[::1]",
            "localhost",
            "LOCALHOST",
        ] {
            assert!(is_loopback_host(host), "{host}");
            assert_eq!(bind_warning(host), None, "{host}");
        }
    }

    #[test]
    fn mapped_loopback_is_recognised() {
        assert!(is_loopback_host("::ffff:127.0.0.1"));
    }

    #[test]
    fn other_hosts_warn() {
        for host in [
            "0.0.0.0",
            "::",
            "192.168.1.5",
            "example.com",
            "",
            "localhost.evil.test",
        ] {
            assert!(!is_loopback_host(host), "{host}");
            assert_eq!(bind_warning(host), Some(PLAIN_HTTP_WARNING), "{host}");
        }
    }
}
