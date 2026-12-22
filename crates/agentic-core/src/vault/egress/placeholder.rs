use sha2::{Digest, Sha256};

pub const PLACEHOLDER_PREFIX: &str = "phx_";
const PLACEHOLDER_SEED: &str = "agentic-egress-placeholder:";
const PLACEHOLDER_HEX_LEN: usize = 24;

pub fn placeholder_for(secret_name: &str) -> String {
    let digest = Sha256::digest(format!("{PLACEHOLDER_SEED}{secret_name}").as_bytes());
    let hex: String = digest.iter().map(|byte| format!("{byte:02x}")).collect();
    format!("{PLACEHOLDER_PREFIX}{}", &hex[..PLACEHOLDER_HEX_LEN])
}
