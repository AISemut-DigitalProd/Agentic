use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use super::error::ParentalError;

const SALT_BYTES: usize = 16;
const HASH_ROUNDS: u32 = 100_000;
pub const MIN_PIN_LEN: usize = 4;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PinHash {
    salt: String,
    hash: String,
}

impl PinHash {
    pub fn create(pin: &str) -> Result<Self, ParentalError> {
        if pin.trim().chars().count() < MIN_PIN_LEN {
            return Err(ParentalError::WeakPin);
        }
        let mut salt = [0u8; SALT_BYTES];
        getrandom::fill(&mut salt).map_err(|error| ParentalError::Storage(error.to_string()))?;
        let salt = hex(&salt);
        let hash = derive(&salt, pin);
        Ok(Self { salt, hash })
    }

    pub fn verify(&self, pin: &str) -> bool {
        constant_time_eq(derive(&self.salt, pin).as_bytes(), self.hash.as_bytes())
    }
}

fn derive(salt: &str, pin: &str) -> String {
    let mut digest = Sha256::digest(format!("{salt}:{pin}").as_bytes());
    for _ in 0..HASH_ROUNDS {
        let mut hasher = Sha256::new();
        hasher.update(digest);
        hasher.update(salt.as_bytes());
        digest = hasher.finalize();
    }
    hex(&digest)
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn constant_time_eq(left: &[u8], right: &[u8]) -> bool {
    if left.len() != right.len() {
        return false;
    }
    left.iter()
        .zip(right)
        .fold(0u8, |acc, (a, b)| acc | (a ^ b))
        == 0
}
