use agentic_core::settings::{
    AgentSettings, DEFAULT_LOCALE_CODE, Secrets, SettingsForm, apply_form, apply_saved_locale,
    locale_codes, normalize_locale_code, saved_locale, settings_view,
};
use agentic_core::ui_text::{
    CHAT_ECHO_LOG, Locale, RUNNING_STATUS, active_locale, localize, render, set_active_locale,
};

const FORM_BASE_URL: &str = "http://127.0.0.1:8080/v1";
const FORM_SANDBOX: &str = "auto";
const INDONESIAN_RUNNING: &str = "Berjalan";

fn form_with_locale(locale: &str) -> SettingsForm {
    SettingsForm {
        base_url: FORM_BASE_URL.into(),
        sandbox_mode: FORM_SANDBOX.into(),
        locale: locale.into(),
        ..SettingsForm::default()
    }
}

#[test]
fn saved_locale_defaults_to_english() {
    let settings = AgentSettings::default();
    assert_eq!(settings.agent_locale, DEFAULT_LOCALE_CODE);
    assert_eq!(saved_locale(&settings), Locale::English);
}

#[test]
fn unknown_saved_codes_fall_back_to_english() {
    let settings = AgentSettings {
        agent_locale: "zz".into(),
        ..AgentSettings::default()
    };
    assert_eq!(saved_locale(&settings), Locale::English);
}

#[test]
fn the_form_saves_a_known_locale_and_ignores_unknown_ones() {
    let mut settings = AgentSettings::default();
    let mut secrets = Secrets::default();
    apply_form(&form_with_locale("en"), &mut settings, &mut secrets).unwrap();
    assert_eq!(settings.agent_locale, "en");
    apply_form(&form_with_locale("ja"), &mut settings, &mut secrets).unwrap();
    assert_eq!(settings.agent_locale, "ja");
    apply_form(&form_with_locale("ar-SA"), &mut settings, &mut secrets).unwrap();
    assert_eq!(settings.agent_locale, "ar");
    apply_form(&form_with_locale("zz"), &mut settings, &mut secrets).unwrap();
    assert_eq!(settings.agent_locale, "ar");
    apply_form(&form_with_locale(""), &mut settings, &mut secrets).unwrap();
    assert_eq!(settings.agent_locale, "ar");
    apply_form(&form_with_locale("en"), &mut settings, &mut secrets).unwrap();
    assert_eq!(settings.agent_locale, "en");
}

#[test]
fn the_view_lists_locales_and_the_saved_choice() {
    let view = settings_view(&AgentSettings::default(), &Secrets::default());
    assert_eq!(view.locale, "en");
    assert_eq!(view.locales, locale_codes());
    assert_eq!(normalize_locale_code("EN-us"), Some("en"));
}

#[test]
fn applying_the_saved_locale_translates_catalog_text() {
    let english = AgentSettings {
        agent_locale: "en".into(),
        ..AgentSettings::default()
    };
    apply_saved_locale(&english);
    assert_eq!(active_locale(), Locale::English);
    assert_eq!(localize(RUNNING_STATUS), RUNNING_STATUS);

    apply_saved_locale(&AgentSettings {
        agent_locale: "id".into(),
        ..AgentSettings::default()
    });
    assert_eq!(active_locale(), Locale::Indonesian);
    assert_eq!(localize(RUNNING_STATUS), INDONESIAN_RUNNING);
    assert_eq!(localize("not in the catalog"), "not in the catalog");
    assert!(!render(CHAT_ECHO_LOG, &[("text", "halo")]).is_empty());
    set_active_locale(Locale::English);
}
