use std::time::Duration;

use super::header_duration::{parse_header_duration, parse_header_seconds};

const RETRY_AFTER_HEADER: &str = "retry-after";
const LIMIT_PREFIX: &str = "x-ratelimit-limit-";
const REMAINING_PREFIX: &str = "x-ratelimit-remaining-";
const RESET_PREFIX: &str = "x-ratelimit-reset-";
const RATE_LIMIT_PREFIX: &str = "x-ratelimit-";
const REQUESTS_MINUTE_TAG: &str = "requests";
const REQUESTS_HOUR_TAG: &str = "requests-1h";
const TOKENS_MINUTE_TAG: &str = "tokens";
const TOKENS_HOUR_TAG: &str = "tokens-1h";

pub type HeaderPairs = [(String, String)];

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct RateLimitBucket {
    pub limit: u64,
    pub remaining: u64,
    pub reset_seconds: f64,
}

impl RateLimitBucket {
    pub fn used(&self) -> u64 {
        self.limit.saturating_sub(self.remaining)
    }

    pub fn is_exhausted(&self) -> bool {
        self.limit > 0 && self.remaining == 0
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct RateLimitState {
    pub requests_minute: RateLimitBucket,
    pub requests_hour: RateLimitBucket,
    pub tokens_minute: RateLimitBucket,
    pub tokens_hour: RateLimitBucket,
}

impl RateLimitState {
    fn buckets(&self) -> [RateLimitBucket; 4] {
        [
            self.requests_minute,
            self.requests_hour,
            self.tokens_minute,
            self.tokens_hour,
        ]
    }
}

fn header<'a>(headers: &'a HeaderPairs, name: &str) -> Option<&'a str> {
    headers
        .iter()
        .find(|(key, _)| key.eq_ignore_ascii_case(name))
        .map(|(_, value)| value.as_str())
}

fn count(headers: &HeaderPairs, prefix: &str, tag: &str) -> u64 {
    header(headers, &format!("{prefix}{tag}"))
        .and_then(parse_header_seconds)
        .map_or(0, |value| value as u64)
}

fn bucket(headers: &HeaderPairs, tag: &str) -> RateLimitBucket {
    RateLimitBucket {
        limit: count(headers, LIMIT_PREFIX, tag),
        remaining: count(headers, REMAINING_PREFIX, tag),
        reset_seconds: header(headers, &format!("{RESET_PREFIX}{tag}"))
            .and_then(parse_header_seconds)
            .unwrap_or(0.0),
    }
}

pub fn parse_rate_limit_state(headers: &HeaderPairs) -> Option<RateLimitState> {
    let present = headers
        .iter()
        .any(|(key, _)| key.to_ascii_lowercase().starts_with(RATE_LIMIT_PREFIX));
    present.then(|| RateLimitState {
        requests_minute: bucket(headers, REQUESTS_MINUTE_TAG),
        requests_hour: bucket(headers, REQUESTS_HOUR_TAG),
        tokens_minute: bucket(headers, TOKENS_MINUTE_TAG),
        tokens_hour: bucket(headers, TOKENS_HOUR_TAG),
    })
}

pub fn reset_after_from_headers(headers: &HeaderPairs) -> Option<Duration> {
    if let Some(retry_after) = header(headers, RETRY_AFTER_HEADER).and_then(parse_header_duration) {
        return Some(retry_after);
    }
    let state = parse_rate_limit_state(headers)?;
    state
        .buckets()
        .iter()
        .filter(|bucket| bucket.is_exhausted() && bucket.reset_seconds > 0.0)
        .map(|bucket| bucket.reset_seconds)
        .min_by(f64::total_cmp)
        .map(Duration::from_secs_f64)
}
