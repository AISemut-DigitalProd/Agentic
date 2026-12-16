use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use sha2::{Digest, Sha256};

const VERIFIER_BYTES: usize = 32;
const STATE_BYTES: usize = 16;

#[derive(Clone, PartialEq, Eq)]
pub struct Pkce {
    pub verifier: String,
    pub challenge: String,
}

impl Pkce {
    pub fn generate() -> Result<Self, String> {
        let verifier = random_token(VERIFIER_BYTES)?;
        Ok(Self {
            challenge: challenge_for(&verifier),
            verifier,
        })
    }
}

pub fn challenge_for(verifier: &str) -> String {
    URL_SAFE_NO_PAD.encode(Sha256::digest(verifier.as_bytes()))
}

pub fn random_state() -> Result<String, String> {
    random_token(STATE_BYTES)
}

fn random_token(len: usize) -> Result<String, String> {
    let mut buffer = vec![0u8; len];
    getrandom::fill(&mut buffer)
        .map_err(|error| format!("OAuth randomness unavailable: {error}"))?;
    Ok(URL_SAFE_NO_PAD.encode(buffer))
}
