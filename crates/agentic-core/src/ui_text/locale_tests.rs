use super::*;
use std::collections::HashSet;

const KNOWN_KEY: &str = "idle_status";
const PLACEHOLDER_KEY: &str = "status_step";
const MISSING_KEY: &str = "no_such_key_anywhere";
const CATALOG_MINIMUM: usize = 200;
const STEP_VALUES: [(&str, &str); 2] = [("step", "3"), ("total", "9")];
const INDONESIAN_IDLE: &str = "Siaga";
const ENGLISH_STEP_RENDERED: &str = "Step 3/9";
const INDONESIAN_STEP_RENDERED: &str = "Langkah 3/9";

fn placeholders(text: &str) -> Vec<String> {
    let mut found: Vec<String> = text
        .split('{')
        .skip(1)
        .filter_map(|part| part.split_once('}').map(|(name, _)| name.to_string()))
        .collect();
    found.sort();
    found
}

fn english_keys() -> Vec<&'static str> {
    catalog_keys(Locale::English).collect()
}

#[test]
fn english_catalog_matches_constants() {
    assert!(english_keys().len() >= CATALOG_MINIMUM);
    assert_eq!(lookup(Locale::English, KNOWN_KEY), Some(IDLE_STATUS));
}

#[test]
fn keys_are_unique_per_locale() {
    for locale in Locale::ALL {
        let keys: Vec<_> = catalog_keys(locale).collect();
        let unique: HashSet<_> = keys.iter().collect();
        assert_eq!(keys.len(), unique.len(), "duplicate key in {locale:?}");
    }
}

#[test]
fn every_english_key_is_translated_in_every_locale() {
    for locale in Locale::ALL {
        for key in english_keys() {
            assert!(lookup(locale, key).is_some(), "{key} missing in {locale:?}");
        }
    }
}

#[test]
fn no_locale_has_keys_unknown_to_english() {
    let english: HashSet<_> = english_keys().into_iter().collect();
    for locale in Locale::ALL {
        for key in catalog_keys(locale) {
            assert!(english.contains(key), "{key} in {locale:?} not in English");
        }
    }
}

#[test]
fn translations_keep_the_same_placeholders() {
    for locale in Locale::ALL {
        for key in english_keys() {
            let english = lookup(Locale::English, key).unwrap_or_default();
            let translated = lookup(locale, key).unwrap_or_default();
            assert_eq!(placeholders(english), placeholders(translated), "{key}");
        }
    }
}

#[test]
fn indonesian_lookup_differs_from_english() {
    assert_eq!(tr_in(Locale::Indonesian, KNOWN_KEY), INDONESIAN_IDLE);
    assert_eq!(tr_in(Locale::English, KNOWN_KEY), IDLE_STATUS);
}

#[test]
fn unknown_key_falls_back_to_the_key_itself() {
    assert_eq!(tr_in(Locale::Indonesian, MISSING_KEY), MISSING_KEY);
}

#[test]
fn render_fills_placeholders_per_locale() {
    let english = tr_render_in(Locale::English, PLACEHOLDER_KEY, &STEP_VALUES);
    let indonesian = tr_render_in(Locale::Indonesian, PLACEHOLDER_KEY, &STEP_VALUES);
    assert_eq!(english, ENGLISH_STEP_RENDERED);
    assert_eq!(indonesian, INDONESIAN_STEP_RENDERED);
}

#[test]
fn locale_codes_parse_with_region_and_case() {
    assert_eq!(Locale::from_code("id"), Some(Locale::Indonesian));
    assert_eq!(Locale::from_code(" ID_id.UTF-8 "), Some(Locale::Indonesian));
    assert_eq!(Locale::from_code("en-US"), Some(Locale::English));
    assert_eq!(Locale::from_code("fr"), Some(Locale::French));
    assert_eq!(Locale::from_code("zh-CN"), Some(Locale::Chinese));
    assert_eq!(Locale::from_code("ja_JP"), Some(Locale::Japanese));
    assert_eq!(Locale::from_code("ko-KR"), Some(Locale::Korean));
    assert_eq!(Locale::from_code("es-MX"), Some(Locale::Spanish));
    assert_eq!(Locale::from_code("de-DE"), Some(Locale::German));
    assert_eq!(Locale::from_code("pt-BR"), Some(Locale::Portuguese));
    assert_eq!(Locale::from_code("ar-SA"), Some(Locale::Arabic));
    assert_eq!(Locale::from_code("xx"), None);
}

#[test]
fn all_locales_render_placeholders_and_have_non_empty_values() {
    for locale in Locale::ALL {
        assert!(!tr_in(locale, KNOWN_KEY).is_empty(), "{locale:?}");
        let rendered = tr_render_in(locale, PLACEHOLDER_KEY, &STEP_VALUES);
        assert!(rendered.contains("3/9"), "{locale:?}: {rendered}");
    }
}

#[test]
fn active_locale_switches_lookup() {
    set_active_locale(Locale::Indonesian);
    assert_eq!(tr(KNOWN_KEY), INDONESIAN_IDLE);
    set_active_locale(DEFAULT_LOCALE);
    assert_eq!(tr(KNOWN_KEY), IDLE_STATUS);
}
