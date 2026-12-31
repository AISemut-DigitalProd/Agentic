use agentic_core::settings::{
    AgentSettings, BASE_URL_REQUIRED_ERROR, ModelEntryForm, Secrets, add_extra_keys, promote_entry,
    remove_entry, roster_rows, save_entry,
};
use agentic_core::ui_text::{
    MODEL_ENTRY_MISSING_ERROR, MODEL_LABEL_TAKEN_ERROR, MODEL_NAME_REQUIRED_ERROR,
};

#[path = "support/settings_fixture.rs"]
mod settings_fixture;

use settings_fixture::{LOCAL_URL, NEW_KEY, NEW_LABEL, NEW_SECRET_NAME, OLD_KEY, entry};

const SECOND_LABEL: &str = "Cadangan";
const SECOND_URL: &str = "https://api.z.ai/api/paas/v4";
const RENAMED_LABEL: &str = "Lokal baru";

fn second() -> ModelEntryForm {
    ModelEntryForm {
        label: SECOND_LABEL.into(),
        base_url: SECOND_URL.into(),
        model: "glm-4.6".into(),
        api_key: NEW_KEY.into(),
        ..ModelEntryForm::default()
    }
}

fn roster() -> (AgentSettings, Secrets) {
    let mut settings = AgentSettings::default();
    let mut secrets = Secrets::default();
    let first = ModelEntryForm {
        api_key: OLD_KEY.into(),
        ..entry()
    };
    save_entry(&first, &mut settings, &mut secrets).unwrap();
    save_entry(&second(), &mut settings, &mut secrets).unwrap();
    (settings, secrets)
}

fn labels(settings: &AgentSettings) -> Vec<&str> {
    settings
        .models
        .iter()
        .map(|model| model.display_label())
        .collect()
}

#[test]
fn first_save_replaces_the_empty_default() {
    let (settings, secrets) = roster();
    assert_eq!(labels(&settings), [NEW_LABEL, SECOND_LABEL]);
    assert_eq!(settings.models[0].base_url, LOCAL_URL);
    assert_eq!(secrets.get(NEW_SECRET_NAME), Some(OLD_KEY));
}

#[test]
fn rows_mark_the_primary_and_hide_keys() {
    let (settings, secrets) = roster();
    let rows = roster_rows(&settings, &secrets);
    assert!(rows[0].primary && !rows[1].primary);
    assert!(rows.iter().all(|row| row.key_saved));
    let json = serde_json::to_string(&rows).unwrap();
    assert!(!json.contains(OLD_KEY) && !json.contains(NEW_KEY));
}

#[test]
fn rename_moves_the_key_and_backup_pool() {
    let (mut settings, mut secrets) = roster();
    add_extra_keys(&mut settings, &mut secrets, NEW_LABEL, &["extra".into()]);
    let renamed = ModelEntryForm {
        original: NEW_LABEL.into(),
        label: RENAMED_LABEL.into(),
        ..entry()
    };
    save_entry(&renamed, &mut settings, &mut secrets).unwrap();
    assert_eq!(labels(&settings), [RENAMED_LABEL, SECOND_LABEL]);
    assert_eq!(secrets.get(NEW_SECRET_NAME), None);
    assert_eq!(secrets.get("model:Lokal baru"), Some(OLD_KEY));
    assert!(settings.agent_key_pool.0.contains_key(RENAMED_LABEL));
    assert!(!settings.agent_key_pool.0.contains_key(NEW_LABEL));
}

#[test]
fn duplicate_display_name_is_refused() {
    let (mut settings, mut secrets) = roster();
    let duplicate = ModelEntryForm {
        label: NEW_LABEL.into(),
        ..second()
    };
    let result = save_entry(&duplicate, &mut settings, &mut secrets);
    assert_eq!(result, Err(MODEL_LABEL_TAKEN_ERROR));
    assert_eq!(settings.models.len(), 2);
}

#[test]
fn invalid_entries_are_refused() {
    let mut settings = AgentSettings::default();
    let mut secrets = Secrets::default();
    let no_url = ModelEntryForm {
        base_url: " ".into(),
        ..entry()
    };
    let no_model = ModelEntryForm {
        model: String::new(),
        ..entry()
    };
    assert_eq!(
        save_entry(&no_url, &mut settings, &mut secrets),
        Err(BASE_URL_REQUIRED_ERROR)
    );
    assert_eq!(
        save_entry(&no_model, &mut settings, &mut secrets),
        Err(MODEL_NAME_REQUIRED_ERROR)
    );
    assert_eq!(settings, AgentSettings::default());
}

#[test]
fn promote_moves_a_model_to_the_front() {
    let (mut settings, _) = roster();
    promote_entry(SECOND_LABEL, &mut settings).unwrap();
    assert_eq!(labels(&settings), [SECOND_LABEL, NEW_LABEL]);
    assert_eq!(
        promote_entry("missing", &mut settings),
        Err(MODEL_ENTRY_MISSING_ERROR)
    );
}

#[test]
fn removing_every_model_restores_the_default() {
    let (mut settings, mut secrets) = roster();
    remove_entry(NEW_LABEL, &mut settings, &mut secrets).unwrap();
    assert_eq!(secrets.get(NEW_SECRET_NAME), None);
    remove_entry(SECOND_LABEL, &mut settings, &mut secrets).unwrap();
    assert_eq!(settings.models, AgentSettings::default().models);
    assert!(roster_rows(&settings, &secrets).is_empty());
}
