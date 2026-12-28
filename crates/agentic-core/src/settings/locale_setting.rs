use super::agent_settings::AgentSettings;
use crate::ui_text::{Locale, locale_override, set_active_locale};

pub const DEFAULT_LOCALE_CODE: &str = "id";

pub fn locale_codes() -> Vec<&'static str> {
    Locale::ALL.into_iter().map(Locale::code).collect()
}

pub fn normalize_locale_code(code: &str) -> Option<&'static str> {
    Locale::from_code(code).map(Locale::code)
}

pub fn saved_locale(settings: &AgentSettings) -> Locale {
    Locale::from_code(&settings.agent_locale)
        .or_else(|| Locale::from_code(DEFAULT_LOCALE_CODE))
        .unwrap_or(Locale::Indonesian)
}

pub fn effective_locale(settings: &AgentSettings) -> Locale {
    locale_override().unwrap_or_else(|| saved_locale(settings))
}

pub fn apply_saved_locale(settings: &AgentSettings) -> Locale {
    let locale = effective_locale(settings);
    set_active_locale(locale);
    locale
}
