use std::sync::OnceLock;

use regex::{Captures, Regex};

const NUMBER_CORE: &str = r"(?P<num>\d{1,3}(?:[.,]\d{3})+(?:[.,]\d+)?|\d+(?:[.,]\d+)?)";
const SCALE_WORDS: &str = r"(?:\s?(?P<scale>[KkMBT]\b|ribu|rb|juta|jt|miliar|milyar|triliun|thousand|million|billion|trillion))?";
const CURRENCY_PREFIX: &str = r"(?:\$|US\$|USD\s?|Rp\.?\s?)";
const HALF_UNIT: f64 = 0.5;
const RELATIVE_SLACK: f64 = 1e-9;
const DECIMAL_BASE: f64 = 10.0;

#[derive(Debug, Clone, PartialEq)]
pub struct Amount {
    pub text: String,
    pub value: f64,
    pub tolerance: f64,
}

fn scale_factor(word: &str) -> f64 {
    match word.to_lowercase().as_str() {
        "k" | "ribu" | "rb" | "thousand" => 1e3,
        "m" | "juta" | "jt" | "million" => 1e6,
        "b" | "miliar" | "milyar" | "billion" => 1e9,
        "t" | "triliun" | "trillion" => 1e12,
        _ => 1.0,
    }
}

const GROUP_DIGITS: usize = 3;

fn decimal_separator(raw: &str) -> Option<char> {
    let last = raw.rfind(['.', ','])?;
    let separator = raw[last..].chars().next()?;
    let other = if separator == '.' { ',' } else { '.' };
    if raw.contains(other) {
        return Some(separator);
    }
    if raw.matches(separator).count() > 1 {
        return None;
    }
    let head_is_group = last <= GROUP_DIGITS;
    let tail_is_group = raw.len() - last - 1 == GROUP_DIGITS;
    if head_is_group && tail_is_group {
        return None;
    }
    Some(separator)
}

fn parse_number(raw: &str) -> Option<(f64, usize)> {
    let decimal = decimal_separator(raw);
    let mut plain = String::with_capacity(raw.len());
    let mut decimals = 0;
    let mut after_decimal = false;
    for ch in raw.chars() {
        if ch.is_ascii_digit() {
            plain.push(ch);
            decimals += usize::from(after_decimal);
        } else if Some(ch) == decimal {
            plain.push('.');
            after_decimal = true;
        }
    }
    plain.parse().ok().map(|value| (value, decimals))
}

fn amount_from(caps: &Captures) -> Option<Amount> {
    let (number, decimals) = parse_number(&caps["num"])?;
    let factor = caps
        .name("scale")
        .map_or(1.0, |word| scale_factor(word.as_str()));
    let value = number * factor;
    let unit = factor / DECIMAL_BASE.powi(decimals as i32);
    Some(Amount {
        text: caps[0].trim().to_string(),
        value,
        tolerance: unit * HALF_UNIT + value.abs() * RELATIVE_SLACK,
    })
}

fn currency_regex() -> &'static Regex {
    static REGEX: OnceLock<Regex> = OnceLock::new();
    REGEX.get_or_init(|| {
        Regex::new(&format!("{CURRENCY_PREFIX}{NUMBER_CORE}{SCALE_WORDS}"))
            .expect("currency pattern is valid")
    })
}

fn number_regex() -> &'static Regex {
    static REGEX: OnceLock<Regex> = OnceLock::new();
    REGEX.get_or_init(|| {
        Regex::new(&format!("{NUMBER_CORE}{SCALE_WORDS}")).expect("number pattern is valid")
    })
}

pub fn currency_amounts(text: &str) -> Vec<Amount> {
    currency_regex()
        .captures_iter(text)
        .filter_map(|caps| amount_from(&caps))
        .collect()
}

pub fn all_amounts(text: &str) -> Vec<f64> {
    number_regex()
        .captures_iter(text)
        .filter_map(|caps| amount_from(&caps))
        .map(|amount| amount.value)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn values(text: &str) -> Vec<f64> {
        currency_amounts(text).iter().map(|a| a.value).collect()
    }

    #[test]
    fn reads_us_and_indonesian_formats() {
        assert_eq!(values("$60,139.33 lalu $41,334"), vec![60139.33, 41334.0]);
        assert_eq!(values("Rp 1.250.000,50"), vec![1250000.5]);
        assert_eq!(
            values("sekitar $44K dan $122.97 miliar"),
            vec![44000.0, 122.97e9]
        );
    }

    #[test]
    fn rounded_amount_tolerates_its_own_precision() {
        let amount = &currency_amounts("$44K")[0];
        assert!((amount.value - 44321.0).abs() <= amount.tolerance);
        assert!((amount.value - 45100.0).abs() > amount.tolerance);
    }

    #[test]
    fn plain_numbers_in_tool_output_are_read() {
        let found = all_amounts("\"price\": 60139.33272289616, volume 27,897,257,900");
        assert!(found.contains(&60139.33272289616));
        assert!(found.contains(&27897257900.0));
    }
}
