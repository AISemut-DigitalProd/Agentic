const BEARER_PREFIX: &str = "Bearer ";

pub fn constant_time_eq(left: &[u8], right: &[u8]) -> bool {
    let length_diff = left.len() ^ right.len();
    let byte_diff = left
        .iter()
        .zip(right.iter())
        .fold(0u8, |acc, (a, b)| acc | (a ^ b));
    length_diff == 0 && byte_diff == 0
}

pub fn authorize(header: Option<&str>, token: &str) -> bool {
    if token.is_empty() {
        return false;
    }
    let Some(presented) = header.and_then(|value| value.strip_prefix(BEARER_PREFIX)) else {
        return false;
    };
    constant_time_eq(presented.trim().as_bytes(), token.as_bytes())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_matching_token() {
        assert!(authorize(Some("Bearer secret"), "secret"));
    }

    #[test]
    fn rejects_wrong_missing_or_empty() {
        assert!(!authorize(Some("Bearer other"), "secret"));
        assert!(!authorize(Some("secret"), "secret"));
        assert!(!authorize(None, "secret"));
        assert!(!authorize(Some("Bearer "), ""));
    }

    #[test]
    fn length_mismatch_fails() {
        assert!(!constant_time_eq(b"abc", b"abcd"));
        assert!(constant_time_eq(b"abc", b"abc"));
    }
}
