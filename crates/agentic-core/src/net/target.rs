use std::net::{IpAddr, SocketAddr};

use reqwest::Url;
use url::Host;

use super::policy::FetchPolicy;

pub const NOT_PUBLIC: &str = "Research is limited to public internet addresses";
const HTTP_PORT: u16 = 80;
const HTTPS_PORT: u16 = 443;

pub struct Pinned {
    pub domain: Option<String>,
    pub address: SocketAddr,
}

pub fn checked_port(url: &Url, policy: &FetchPolicy) -> Result<u16, String> {
    let standard = match url.scheme() {
        "http" => HTTP_PORT,
        "https" => HTTPS_PORT,
        _ => return Err("Research requires an HTTP or HTTPS URL".into()),
    };
    let port = url.port_or_known_default().unwrap_or(standard);
    let has_credentials = !url.username().is_empty() || url.password().is_some();
    if (policy.standard_ports_only && port != standard) || has_credentials {
        return Err("Research requires a standard port and a URL without credentials".into());
    }
    Ok(port)
}

pub async fn pin_address(url: &Url, port: u16, policy: &FetchPolicy) -> Result<Pinned, String> {
    match url.host().ok_or("Research URL requires a host")? {
        Host::Domain(domain) => resolve_domain(domain, port, policy).await,
        Host::Ipv4(ip) => literal(IpAddr::V4(ip), port, policy),
        Host::Ipv6(ip) => literal(IpAddr::V6(ip), port, policy),
    }
}

async fn resolve_domain(domain: &str, port: u16, policy: &FetchPolicy) -> Result<Pinned, String> {
    let addresses: Vec<SocketAddr> = tokio::net::lookup_host((domain, port))
        .await
        .map_err(|_| "Could not resolve research host")?
        .collect();
    if addresses
        .iter()
        .any(|addr| !(policy.allow_address)(addr.ip()))
    {
        return Err(NOT_PUBLIC.into());
    }
    let address = *addresses.first().ok_or("No address for research host")?;
    Ok(Pinned {
        domain: Some(domain.to_string()),
        address,
    })
}

fn literal(ip: IpAddr, port: u16, policy: &FetchPolicy) -> Result<Pinned, String> {
    if !(policy.allow_address)(ip) {
        return Err(NOT_PUBLIC.into());
    }
    Ok(Pinned {
        domain: None,
        address: SocketAddr::new(ip, port),
    })
}
