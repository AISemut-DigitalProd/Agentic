use std::net::IpAddr;

use url::{Host, Url};

const LOCAL_SUFFIXES: [&str; 2] = [".local", ".localhost"];
const LOCALHOST: &str = "localhost";

pub fn is_local_url(raw: &str) -> bool {
    let Ok(url) = Url::parse(raw) else {
        return true;
    };
    match url.host() {
        Some(Host::Domain(domain)) => is_local_domain(domain),
        Some(Host::Ipv4(ip)) => is_local_ip(IpAddr::V4(ip)),
        Some(Host::Ipv6(ip)) => is_local_ip(IpAddr::V6(ip)),
        None => true,
    }
}

fn is_local_domain(domain: &str) -> bool {
    let lower = domain.trim_end_matches('.').to_ascii_lowercase();
    lower == LOCALHOST
        || !lower.contains('.')
        || LOCAL_SUFFIXES.iter().any(|suffix| lower.ends_with(suffix))
}

fn is_local_ip(ip: IpAddr) -> bool {
    !super::ip::public_ip(ip)
}
