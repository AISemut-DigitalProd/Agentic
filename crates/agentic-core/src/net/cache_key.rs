use sha2::{Digest, Sha256};

pub const LIMIT_BUCKETS: [usize; 4] = [10, 20, 50, 100];
const DIGEST_CHARS: usize = 16;
const SLUG_CHARS: usize = 60;
const DEFAULT_SLUG: &str = "page";
const KEY_SEPARATOR: char = '\n';
const EXTRACT_FORMAT_VERSION: u32 = 2;

pub fn bucket_limit(limit: usize) -> usize {
    LIMIT_BUCKETS
        .iter()
        .copied()
        .find(|bucket| limit <= *bucket)
        .unwrap_or(LIMIT_BUCKETS[LIMIT_BUCKETS.len() - 1])
}

pub fn normalize_query(query: &str) -> String {
    query
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
}

pub fn search_key(provider: &str, query: &str, limit: usize) -> String {
    let bucket = bucket_limit(limit);
    format!(
        "{provider}{KEY_SEPARATOR}{}{KEY_SEPARATOR}{bucket}",
        normalize_query(query)
    )
}

pub fn extract_digest(url: &str) -> String {
    let hash = Sha256::digest(format!("{EXTRACT_FORMAT_VERSION}{KEY_SEPARATOR}{url}").as_bytes());
    let hex: String = hash.iter().map(|byte| format!("{byte:02x}")).collect();
    hex.chars().take(DIGEST_CHARS).collect()
}

pub fn host_slug(host: &str) -> String {
    let slug: String = host
        .chars()
        .map(|character| {
            if character.is_ascii_alphanumeric() || matches!(character, '.' | '_' | '-') {
                character
            } else {
                '_'
            }
        })
        .take(SLUG_CHARS)
        .collect();
    if slug.is_empty() {
        DEFAULT_SLUG.to_string()
    } else {
        slug
    }
}
