use agentic_core::settings::{
    AgentSettings, BASE_URL_REQUIRED_ERROR, BASE_URL_SCHEME_ERROR, EMBED_PAIR_ERROR,
    EMBED_URL_SCHEME_ERROR, SANDBOX_MODE_ERROR, SettingsForm, apply_form, validate_form,
};

#[allow(dead_code)]
#[path = "support/settings_fixture.rs"]
mod settings_fixture;

use settings_fixture::{form, stored_secrets};

#[test]
fn validation_rejects_bad_fields() {
    let cases = [
        (
            SettingsForm {
                base_url: " ".into(),
                ..form()
            },
            BASE_URL_REQUIRED_ERROR,
        ),
        (
            SettingsForm {
                base_url: "ftp://x".into(),
                ..form()
            },
            BASE_URL_SCHEME_ERROR,
        ),
        (
            SettingsForm {
                sandbox_mode: "local".into(),
                ..form()
            },
            SANDBOX_MODE_ERROR,
        ),
        (
            SettingsForm {
                embed_base: "http://e".into(),
                ..form()
            },
            EMBED_PAIR_ERROR,
        ),
        (
            SettingsForm {
                embed_base: "e.example".into(),
                embed_model: "bge".into(),
                ..form()
            },
            EMBED_URL_SCHEME_ERROR,
        ),
    ];
    for (bad, expected) in cases {
        assert_eq!(validate_form(&bad), Err(expected));
    }
    assert_eq!(validate_form(&form()), Ok(()));
}

#[test]
fn invalid_form_leaves_settings_untouched() {
    let mut settings = AgentSettings::default();
    let mut secrets = stored_secrets();
    let bad = SettingsForm {
        base_url: String::new(),
        ..form()
    };
    assert!(apply_form(&bad, &mut settings, &mut secrets).is_err());
    assert_eq!(settings, AgentSettings::default());
    assert_eq!(secrets, stored_secrets());
}
