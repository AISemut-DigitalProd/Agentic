use agentic_core::watch::{UNKNOWN_CONDITION, WatchCondition, parse_condition, parse_number};

const PRICE_LIMIT: f64 = 500_000.0;

#[test]
fn numbers_parse_from_prices() {
    assert_eq!(parse_number("Rp 499.000"), Some(499_000.0));
    assert_eq!(parse_number("500000"), Some(500_000.0));
    assert_eq!(parse_number("$1,299.50"), Some(1_299.5));
    assert_eq!(parse_number("1.299,50"), Some(1_299.5));
    assert_eq!(parse_number("habis"), None);
}

#[test]
fn indonesian_threshold_conditions_parse() {
    assert_eq!(
        parse_condition("harga di bawah 500000"),
        Ok(WatchCondition::NumberBelow(PRICE_LIMIT))
    );
    assert_eq!(
        parse_condition("harga di atas Rp 500.000"),
        Ok(WatchCondition::NumberAbove(PRICE_LIMIT))
    );
}

#[test]
fn english_conditions_parse() {
    assert_eq!(
        parse_condition("price below 500000"),
        Ok(WatchCondition::NumberBelow(PRICE_LIMIT))
    );
    assert_eq!(
        parse_condition("text changed"),
        Ok(WatchCondition::TextChanged)
    );
    assert_eq!(
        parse_condition("contains \"In Stock\""),
        Ok(WatchCondition::TextContains("In Stock".into()))
    );
}

#[test]
fn indonesian_change_and_contains_parse() {
    assert_eq!(
        parse_condition("teks berubah"),
        Ok(WatchCondition::TextChanged)
    );
    assert_eq!(
        parse_condition("mengandung stok tersedia"),
        Ok(WatchCondition::TextContains("stok tersedia".into()))
    );
}

#[test]
fn unknown_condition_is_rejected() {
    assert_eq!(
        parse_condition("terserah"),
        Err(UNKNOWN_CONDITION.to_string())
    );
}

#[test]
fn conditions_evaluate_against_values() {
    let below = WatchCondition::NumberBelow(PRICE_LIMIT);
    assert!(below.is_met("Rp 499.000", None));
    assert!(!below.is_met("Rp 550.000", None));
    let changed = WatchCondition::TextChanged;
    assert!(!changed.is_met("a", None));
    assert!(!changed.is_met("a", Some("a")));
    assert!(changed.is_met("b", Some("a")));
    let contains = WatchCondition::TextContains("stok".into());
    assert!(contains.is_met("Ada STOK baru", None));
}
