use std::fs;

use agentic_core::settings::AppPaths;
use agentic_core::skills::{SkillLibrary, export_document, parse_skill_document};
use tempfile::TempDir;

const BODY: &str = "# Pay bills\n\n## Steps\n1. Open the bank page\n2. Click Pay\n";

fn library() -> (TempDir, SkillLibrary) {
    let dir = TempDir::new().unwrap();
    let paths = AppPaths::at(dir.path());
    let lib = SkillLibrary::new(paths.skills_dir(), paths.skill_ledger_file());
    fs::create_dir_all(lib.dir()).unwrap();
    (dir, lib)
}

fn write(lib: &SkillLibrary, name: &str, text: &str) {
    fs::write(lib.dir().join(format!("{name}.md")), text).unwrap();
}

#[test]
fn export_writes_standard_folder_with_front_matter() {
    let (dir, lib) = library();
    write(
        &lib,
        "pay-bills",
        &format!(
            "---\nname: pay-bills\ndescription: Pay monthly bills\ntags: [bank]\nlearned: true\n---\n\n{BODY}"
        ),
    );
    let out = dir.path().join("export");
    let path = lib.export_skill("pay-bills", &out).unwrap();
    assert_eq!(path, out.join("pay-bills").join("SKILL.md"));
    let text = fs::read_to_string(path).unwrap();
    assert!(text.starts_with("---\nname: pay-bills\ndescription: \"Pay monthly bills\"\n---\n\n"));
    assert!(!text.contains("learned"));
    assert!(text.ends_with(BODY));
}

#[test]
fn export_then_parse_round_trips_name_description_and_body() {
    let (dir, lib) = library();
    write(
        &lib,
        "pay-bills",
        &format!("---\nname: pay-bills\ndescription: Pay monthly bills\n---\n\n{BODY}"),
    );
    let out = dir.path().join("export");
    let path = lib.export_skill("pay-bills", &out).unwrap();
    let document = parse_skill_document(&fs::read_to_string(path).unwrap());
    assert_eq!(document.name, "pay-bills");
    assert_eq!(document.description, "Pay monthly bills");
    assert_eq!(document.body, BODY.trim());
}

#[test]
fn nested_skill_file_without_front_matter_still_exports() {
    let (dir, lib) = library();
    let nested = lib.dir().join("plain");
    fs::create_dir_all(&nested).unwrap();
    fs::write(nested.join("SKILL.md"), "# Plain\nDo the thing.\n").unwrap();
    let path = lib
        .export_skill("plain", &dir.path().join("export"))
        .unwrap();
    let document = parse_skill_document(&fs::read_to_string(path).unwrap());
    assert_eq!(document.name, "plain");
    assert_eq!(document.description, "Do the thing.");
}

#[test]
fn unsafe_names_are_refused() {
    let (dir, lib) = library();
    write(&lib, "ok", "# ok\n");
    let out = dir.path().join("export");
    assert!(lib.export_skill("../ok", &out).is_err());
    assert!(lib.export_skill("a/b", &out).is_err());
    assert!(lib.export_skill("missing", &out).is_err());
    assert!(export_document("..\\evil", "# x").is_err());
    assert!(!out.exists());
}

#[test]
fn folder_name_is_sanitised_to_a_slug() {
    let (_dir, _lib) = library();
    let (slug, markdown) = export_document("Pay Bills!", "# x\nbody\n").unwrap();
    assert_eq!(slug, "pay-bills");
    assert!(markdown.starts_with("---\nname: pay-bills\n"));
}
