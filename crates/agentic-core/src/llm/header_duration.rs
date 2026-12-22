use std::time::Duration;

const MILLIS_PER_SECOND: f64 = 1000.0;
const SECONDS_PER_MINUTE: f64 = 60.0;
const SECONDS_PER_HOUR: f64 = 3600.0;
const MILLISECOND_UNIT: &str = "ms";
const SECOND_UNIT: &str = "s";
const MINUTE_UNIT: &str = "m";
const HOUR_UNIT: &str = "h";

pub fn parse_header_seconds(value: &str) -> Option<f64> {
    let trimmed = value.trim();
    if let Ok(seconds) = trimmed.parse::<f64>() {
        return valid_seconds(seconds);
    }
    parse_compound(trimmed)
}

pub fn parse_header_duration(value: &str) -> Option<Duration> {
    parse_header_seconds(value).map(Duration::from_secs_f64)
}

fn valid_seconds(seconds: f64) -> Option<f64> {
    (seconds.is_finite() && seconds >= 0.0).then_some(seconds)
}

fn parse_compound(text: &str) -> Option<f64> {
    if text.is_empty() {
        return None;
    }
    let mut total = 0.0;
    let mut rest = text;
    while !rest.is_empty() {
        let number_end = rest
            .find(|c: char| !(c.is_ascii_digit() || c == '.'))
            .filter(|end| *end > 0)?;
        let number: f64 = rest[..number_end].parse().ok()?;
        let after_number = &rest[number_end..];
        let unit_end = after_number
            .find(|c: char| c.is_ascii_digit() || c == '.')
            .unwrap_or(after_number.len());
        total += number * unit_seconds(&after_number[..unit_end])?;
        rest = &after_number[unit_end..];
    }
    valid_seconds(total)
}

fn unit_seconds(unit: &str) -> Option<f64> {
    match unit {
        MILLISECOND_UNIT => Some(1.0 / MILLIS_PER_SECOND),
        SECOND_UNIT => Some(1.0),
        MINUTE_UNIT => Some(SECONDS_PER_MINUTE),
        HOUR_UNIT => Some(SECONDS_PER_HOUR),
        _ => None,
    }
}
