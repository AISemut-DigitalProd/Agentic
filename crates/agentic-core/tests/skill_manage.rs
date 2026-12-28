use std::fs;
use std::path::Path;

use agentic_core::settings::AppPaths;
use agentic_core::skills::{
    ImportChoice, SKILL_NOT_FOUND, SkillLibrary, frontmatter_value, import_skills,
};
use tempfile::TempDir;

const SECRET_EMAIL: &str = "budi.santoso@example.com";
const FLAT_SKILL: &str = "checkout";
const NESTED_SKILL: &str = "booking";

fn write(path: &Path, text: &str) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

fn library() -> (TempDir, SkillLibrary) {
    let data = TempDir::new().unwrap();
    let paths = AppPaths::at(data.path());
    let library = SkillLibrary::new(paths.skills_dir(), paths.skill_ledger_file());
    (data, library)
}

#[test]
fn summaries_report_provenance_and_description() {
    let (_data, library) = library();
    write(
        &library.dir().join("made.md"),
        "---\nprovenance: agent-made\ndescription: Buat laporan\n---\n# Made\n",
    );
    write(
        &library.dir().join("plain.md"),
        "# Plain\nTanpa frontmatter\n",
    );
    let summaries = library.summaries();
    assert_eq!(summaries[0].name, "made");
    assert_eq!(summaries[0].provenance, "agent-made");
    assert_eq!(summaries[0].description, "Buat laporan");
    assert_eq!(summaries[1].provenance, "manual");
    assert_eq!(summaries[1].imported_from, None);
}

#[test]
fn imported_skills_show_their_source_agent() {
    let (_data, library) = library();
    let home = TempDir::new().unwrap();
    write(
        &home.path().join(".claude/skills/checkout.md"),
        "---\ndescription: Pay\n---\n# Checkout\n",
    );
    let choice = ImportChoice {
        agent: "claude".into(),
        name: FLAT_SKILL.into(),
    };
    let report = import_skills(home.path(), &library, &[choice]);
    assert_eq!(report.imported, ["claude/checkout"]);
    let summary = &library.summaries()[0];
    assert_eq!(summary.provenance, "imported");
    assert_eq!(summary.imported_from.as_deref(), Some("claude"));
}

#[test]
fn read_markdown_returns_the_file_or_reports_missing() {
    let (_data, library) = library();
    write(&library.dir().join("checkout.md"), "# Checkout\n");
    assert_eq!(library.read_markdown(FLAT_SKILL).unwrap(), "# Checkout\n");
    assert_eq!(library.read_markdown("nope").unwrap_err(), SKILL_NOT_FOUND);
}

#[test]
fn delete_removes_flat_and_nested_skills() {
    let (_data, library) = library();
    write(&library.dir().join("checkout.md"), "# Checkout\n");
    write(&library.dir().join("booking/SKILL.md"), "# Booking\n");
    write(&library.dir().join("booking/extra.txt"), "x");
    assert_eq!(library.delete_skill(FLAT_SKILL).unwrap(), FLAT_SKILL);
    assert_eq!(library.delete_skill(NESTED_SKILL).unwrap(), NESTED_SKILL);
    assert!(library.entries().is_empty());
    assert!(!library.dir().join("booking").exists());
    assert_eq!(
        library.delete_skill(FLAT_SKILL).unwrap_err(),
        SKILL_NOT_FOUND
    );
}

#[test]
fn delete_refuses_path_traversal_names() {
    let (data, library) = library();
    write(&data.path().join("outside.md"), "# Outside\n");
    assert!(library.delete_skill("../outside").is_err());
    assert!(data.path().join("outside.md").exists());
}

#[test]
fn export_writes_a_scrubbed_skill_folder_without_touching_the_original() {
    let (_data, library) = library();
    let original =
        format!("---\ndescription: Kirim ke {SECRET_EMAIL}\n---\n# Kirim\nEmail {SECRET_EMAIL}\n");
    write(&library.dir().join("kirim.md"), &original);
    let out = TempDir::new().unwrap();
    let written = library.export_skill("kirim", out.path()).unwrap();
    let exported = fs::read_to_string(&written).unwrap();
    assert!(written.ends_with("kirim/SKILL.md"));
    assert!(!exported.contains(SECRET_EMAIL));
    assert_eq!(library.read_markdown("kirim").unwrap(), original);
}

#[test]
fn frontmatter_value_reads_only_the_header_block() {
    let text = "---\nprovenance: imported\n---\nprovenance: agent-made\n";
    assert_eq!(
        frontmatter_value(text, "provenance").as_deref(),
        Some("imported")
    );
    assert_eq!(frontmatter_value("# no header", "provenance"), None);
}
