use std::net::IpAddr;
use std::time::Duration;

use super::ip::public_ip;

pub const MAX_REDIRECTS: usize = 5;
pub const MAX_BODY_BYTES: usize = 2 * 1024 * 1024;
pub const FETCH_TIMEOUT: Duration = Duration::from_secs(15);

#[derive(Debug, Clone, Copy)]
pub struct FetchPolicy {
    pub allow_address: fn(IpAddr) -> bool,
    pub standard_ports_only: bool,
    pub max_redirects: usize,
    pub max_body_bytes: usize,
    pub timeout: Duration,
}

impl FetchPolicy {
    pub fn public() -> Self {
        Self {
            allow_address: public_ip,
            standard_ports_only: true,
            max_redirects: MAX_REDIRECTS,
            max_body_bytes: MAX_BODY_BYTES,
            timeout: FETCH_TIMEOUT,
        }
    }
}

impl Default for FetchPolicy {
    fn default() -> Self {
        Self::public()
    }
}
