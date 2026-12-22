use std::cmp::Reverse;

use base64::Engine;
use base64::engine::general_purpose::{STANDARD, STANDARD_NO_PAD, URL_SAFE, URL_SAFE_NO_PAD};
use url::form_urlencoded::byte_serialize;

const FORM_SPACE: &str = "+";
const PERCENT_SPACE: &str = "%20";

pub fn secret_variants(secret: &str) -> Vec<String> {
    if secret.is_empty() {
        return Vec::new();
    }
    let bytes = secret.as_bytes();
    let form_encoded: String = byte_serialize(bytes).collect();
    let mut variants = vec![
        secret.to_string(),
        STANDARD.encode(bytes),
        STANDARD_NO_PAD.encode(bytes),
        URL_SAFE.encode(bytes),
        URL_SAFE_NO_PAD.encode(bytes),
        form_encoded.replace(FORM_SPACE, PERCENT_SPACE),
        form_encoded,
    ];
    variants.sort();
    variants.dedup();
    variants.sort_by_key(|variant| Reverse(variant.len()));
    variants
}
