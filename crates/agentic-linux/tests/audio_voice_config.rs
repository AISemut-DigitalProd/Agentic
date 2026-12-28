use std::ffi::OsString;
use std::path::PathBuf;

use agentic_linux::audio::{MODEL_ENV, plain_speech, resolve_model};

#[test]
fn the_environment_variable_overrides_the_setting() {
    let model = resolve_model(
        Some(OsString::from("/env/model.bin")),
        "/settings/model.bin",
    );
    assert_eq!(model, Some(PathBuf::from("/env/model.bin")));
}

#[test]
fn the_setting_is_used_when_the_environment_is_unset_or_blank() {
    let expected = Some(PathBuf::from("/settings/model.bin"));
    assert_eq!(resolve_model(None, " /settings/model.bin "), expected);
    assert_eq!(
        resolve_model(Some(OsString::new()), "/settings/model.bin"),
        expected
    );
}

#[test]
fn no_model_anywhere_resolves_to_nothing() {
    assert_eq!(resolve_model(None, "  "), None);
    assert_eq!(MODEL_ENV, "AGENTIC_WHISPER_MODEL");
}

#[test]
fn transcripts_become_plain_prompt_text() {
    let transcript = "[00:00-00:30] buka pengaturan\n[00:30-01:00] lalu simpan";
    assert_eq!(plain_speech(transcript), "buka pengaturan lalu simpan");
}
