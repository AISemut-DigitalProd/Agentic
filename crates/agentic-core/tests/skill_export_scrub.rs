use std::fs;

use agentic_core::settings::AppPaths;
use agentic_core::skills::{
    DemonstratedSkill, LearnedSkill, SkillLibrary, SkillVariable, scrub_for_export,
};
use tempfile::TempDir;

const EMAIL: &str = "budi.santoso@example.com";
const PHONE: &str = "+62 812 3456 7890";
const TOKEN_URL: &str = "https://app.example.com/reset?token=abc123secret";
const HOME_PATH: &str = "/home/budi/Documents/invoice.pdf";
const TYPED_VALUE: &str = "Rahasia Budi 42";

fn demonstrated() -> DemonstratedSkill {
    DemonstratedSkill {
        name: "file-invoice".into(),
        skill: LearnedSkill {
            description: format!("Send invoices to {EMAIL}"),
            tags: vec!["invoice".into()],
            steps: vec![
                format!("Open {TOKEN_URL}"),
                format!("Type \"{TYPED_VALUE}\" into the name field"),
                format!("Fill {EMAIL} in the email field"),
                format!("Call {PHONE} if it fails"),
                format!("Upload {HOME_PATH}"),
            ],
            verification: "The confirmation page is visible".into(),
            pitfalls: vec![],
        },
        variables: vec![SkillVariable {
            name: "email".into(),
            description: "Account email".into(),
        }],
    }
}

#[test]
fn example_recorded_skill_is_scrubbed_on_export() {
    let dir = TempDir::new().unwrap();
    let paths = AppPaths::at(dir.path());
    let lib = SkillLibrary::new(paths.skills_dir(), paths.skill_ledger_file());
    lib.save_demonstrated(&demonstrated()).unwrap();
    let out = dir.path().join("export");
    let path = lib.export_skill("file-invoice", &out).unwrap();
    let text = fs::read_to_string(path).unwrap();
    for leaked in [
        "budi",
        "example.com/reset?",
        "abc123secret",
        TYPED_VALUE,
        "3456",
    ] {
        assert!(!text.contains(leaked), "leaked {leaked}: {text}");
    }
    assert!(text.contains("<email>"));
    assert!(text.contains("<phone>"));
    assert!(text.contains("<value>"));
    assert!(text.contains("https://app.example.com/reset"));
    assert!(text.contains("~/Documents/invoice.pdf"));
}

#[test]
fn secrets_are_redacted_by_the_shared_redactor() {
    let scrubbed = scrub_for_export("export API_TOKEN=abcdefghijklmnopqrstuvwxyz0123");
    assert!(!scrubbed.contains("abcdefghijklmnopqrstuvwxyz0123"));
}

#[test]
fn ordinary_text_is_left_alone() {
    let text = "1. Open https://example.com/docs\n2. Click Save at 10:30 on 2026-12-22\n";
    assert_eq!(scrub_for_export(text), text);
}

#[test]
fn other_home_path_styles_are_masked() {
    let scrubbed = scrub_for_export("/Users/ani/x and C:\\Users\\ani\\x and /root/y");
    assert!(!scrubbed.contains("ani"));
    assert!(!scrubbed.contains("root"));
}
