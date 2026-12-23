#![allow(dead_code)]

use agentic_core::settings::{Secrets, SettingsForm};

pub const OLD_KEY: &str = "kb-old-secret";
pub const NEW_KEY: &str = "kb-new-secret";
pub const EMBED_KEY: &str = "kb-embed-secret";
pub const OLD_SECRET_NAME: &str = "model:Model utama";
pub const NEW_LABEL: &str = "Lokal";
pub const NEW_SECRET_NAME: &str = "model:Lokal";

pub fn form() -> SettingsForm {
    SettingsForm {
        label: NEW_LABEL.into(),
        base_url: " http://127.0.0.1:8080/v1 ".into(),
        model: "qwen".into(),
        sandbox_mode: "docker".into(),
        auto_allow: true,
        ..SettingsForm::default()
    }
}

pub fn stored_secrets() -> Secrets {
    Secrets::from([(OLD_SECRET_NAME.to_string(), OLD_KEY.to_string())])
}
