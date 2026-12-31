#![allow(dead_code)]

use agentic_core::settings::{ModelEntryForm, Secrets, SettingsForm};

pub const OLD_KEY: &str = "kb-old-secret";
pub const NEW_KEY: &str = "kb-new-secret";
pub const EMBED_KEY: &str = "kb-embed-secret";
pub const OLD_SECRET_NAME: &str = "model:Model utama";
pub const NEW_LABEL: &str = "Lokal";
pub const NEW_SECRET_NAME: &str = "model:Lokal";

pub const LOCAL_URL: &str = "http://127.0.0.1:8080/v1";

pub fn entry() -> ModelEntryForm {
    ModelEntryForm {
        label: NEW_LABEL.into(),
        base_url: format!(" {LOCAL_URL}/ "),
        model: "qwen".into(),
        ..ModelEntryForm::default()
    }
}

pub fn form() -> SettingsForm {
    SettingsForm {
        sandbox_mode: "docker".into(),
        auto_allow: true,
        ..SettingsForm::default()
    }
}

pub fn stored_secrets() -> Secrets {
    Secrets::from([(OLD_SECRET_NAME.to_string(), OLD_KEY.to_string())])
}
