use super::locale::{FALLBACK_LOCALE, Locale, active_locale};
use super::{Entry, english, indonesian, locales, render_literal};

fn tables(locale: Locale) -> &'static [&'static [Entry]] {
    match locale {
        Locale::English => english::TABLES,
        Locale::Indonesian => indonesian::TABLES,
        Locale::Spanish => locales::es::TABLES,
        Locale::French => locales::fr::TABLES,
        Locale::German => locales::de::TABLES,
        Locale::Portuguese => locales::pt::TABLES,
        Locale::Chinese => locales::zh::TABLES,
        Locale::Japanese => locales::ja::TABLES,
        Locale::Korean => locales::ko::TABLES,
        Locale::Arabic => locales::ar::TABLES,
    }
}

pub fn catalog_keys(locale: Locale) -> impl Iterator<Item = &'static str> {
    tables(locale)
        .iter()
        .flat_map(|table| table.iter().map(|(key, _)| *key))
}

pub fn lookup(locale: Locale, key: &str) -> Option<&'static str> {
    tables(locale)
        .iter()
        .flat_map(|table| table.iter())
        .find(|(entry_key, _)| *entry_key == key)
        .map(|(_, text)| *text)
}

pub fn tr_in(locale: Locale, key: &str) -> &str {
    lookup(locale, key)
        .or_else(|| lookup(FALLBACK_LOCALE, key))
        .unwrap_or(key)
}

pub fn localize(text: &str) -> &str {
    let locale = active_locale();
    if locale == FALLBACK_LOCALE {
        return text;
    }
    english::TABLES
        .iter()
        .flat_map(|table| table.iter())
        .find(|(_, english_text)| *english_text == text)
        .map_or(text, |(key, _)| tr_in(locale, key))
}

pub fn tr(key: &str) -> &str {
    tr_in(active_locale(), key)
}

pub fn tr_render_in(locale: Locale, key: &str, values: &[(&str, &str)]) -> String {
    render_literal(tr_in(locale, key), values)
}

pub fn tr_render(key: &str, values: &[(&str, &str)]) -> String {
    tr_render_in(active_locale(), key, values)
}
