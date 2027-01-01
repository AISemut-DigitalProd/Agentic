use std::sync::atomic::{AtomicU8, Ordering};

pub const LOCALE_ENV_VAR: &str = "AGENTIC_LOCALE";
pub const DEFAULT_LOCALE: Locale = Locale::English;
pub const FALLBACK_LOCALE: Locale = Locale::English;

const ENGLISH_CODE: &str = "en";
const INDONESIAN_CODE: &str = "id";
const SPANISH_CODE: &str = "es";
const FRENCH_CODE: &str = "fr";
const GERMAN_CODE: &str = "de";
const PORTUGUESE_CODE: &str = "pt";
const CHINESE_CODE: &str = "zh";
const JAPANESE_CODE: &str = "ja";
const KOREAN_CODE: &str = "ko";
const ARABIC_CODE: &str = "ar";
const LANGUAGE_SEPARATORS: [char; 3] = ['-', '_', '.'];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Locale {
    English,
    Indonesian,
    Spanish,
    French,
    German,
    Portuguese,
    Chinese,
    Japanese,
    Korean,
    Arabic,
}

impl Locale {
    pub const ALL: [Locale; 10] = [
        Locale::English,
        Locale::Indonesian,
        Locale::Chinese,
        Locale::Japanese,
        Locale::Korean,
        Locale::Spanish,
        Locale::French,
        Locale::German,
        Locale::Portuguese,
        Locale::Arabic,
    ];

    pub fn code(self) -> &'static str {
        match self {
            Locale::English => ENGLISH_CODE,
            Locale::Indonesian => INDONESIAN_CODE,
            Locale::Spanish => SPANISH_CODE,
            Locale::French => FRENCH_CODE,
            Locale::German => GERMAN_CODE,
            Locale::Portuguese => PORTUGUESE_CODE,
            Locale::Chinese => CHINESE_CODE,
            Locale::Japanese => JAPANESE_CODE,
            Locale::Korean => KOREAN_CODE,
            Locale::Arabic => ARABIC_CODE,
        }
    }

    pub fn from_code(code: &str) -> Option<Locale> {
        let normalized = code.trim().to_ascii_lowercase();
        let language = normalized
            .split(LANGUAGE_SEPARATORS)
            .next()
            .unwrap_or_default();
        Locale::ALL
            .into_iter()
            .find(|locale| locale.code() == language)
    }

    fn from_index(index: u8) -> Locale {
        Locale::ALL
            .into_iter()
            .find(|locale| *locale as u8 == index)
            .unwrap_or(DEFAULT_LOCALE)
    }
}

static ACTIVE_LOCALE: AtomicU8 = AtomicU8::new(DEFAULT_LOCALE as u8);

pub fn active_locale() -> Locale {
    Locale::from_index(ACTIVE_LOCALE.load(Ordering::Relaxed))
}

pub fn set_active_locale(locale: Locale) {
    ACTIVE_LOCALE.store(locale as u8, Ordering::Relaxed);
}

pub fn locale_override() -> Option<Locale> {
    std::env::var(LOCALE_ENV_VAR)
        .ok()
        .and_then(|code| Locale::from_code(&code))
}

pub fn locale_from_env() -> Locale {
    locale_override().unwrap_or(DEFAULT_LOCALE)
}

pub fn init_locale_from_env() -> Locale {
    let locale = locale_from_env();
    set_active_locale(locale);
    locale
}
