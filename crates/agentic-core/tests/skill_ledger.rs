use std::fs;

use agentic_core::settings::AppPaths;
use agentic_core::skills::{
    LearnedSkill, MAX_LEARNED_NOTES, NO_STATS, SkillLibrary, SkillStats, evolve_skill_file,
    patch_skill_file, success_rate,
};
use tempfile::TempDir;

fn library() -> (TempDir, SkillLibrary) {
    let dir = TempDir::new().unwrap();
    let paths = AppPaths::at(dir.path());
    (
        dir,
        SkillLibrary::new(paths.skills_dir(), paths.skill_ledger_file()),
    )
}

#[test]
fn records_use_outcome_and_rate() {
    let (_dir, lib) = library();
    lib.record_use("demo");
    lib.record_outcome("demo", true);
    lib.record_outcome("demo", true);
    lib.record_outcome("demo", false);
    let stats = &lib.ledger()["demo"];
    assert_eq!((stats.uses, stats.successes, stats.failures), (1, 2, 1));
    assert!(stats.last_used_at > 0);
    assert!((success_rate(stats) - 2.0 / 3.0).abs() < 1e-3);
    assert_eq!(success_rate(&SkillStats::default()), 0.0);
    assert!(
        fs::read_to_string(lib.ledger_path())
            .unwrap()
            .contains("\"uses\": 1")
    );
}

#[test]
fn failure_lesson_revision_and_dedupe() {
    let (_dir, lib) = library();
    lib.record_failure_lesson("demo", "Timeout on payment dialog");
    lib.record_failure_lesson("demo", "Timeout on payment dialog");
    lib.record_revision("demo", "added wait step");
    let stats = &lib.ledger()["demo"];
    assert_eq!(
        stats.last_error.as_deref(),
        Some("Timeout on payment dialog")
    );
    assert_eq!(stats.learned_notes.len(), 2);
    assert_eq!(stats.revisions, 1);
    assert!(stats.last_patched_at > 0);
}

#[test]
fn learned_notes_keep_ten_newest() {
    let (_dir, lib) = library();
    for index in 0..14 {
        lib.record_note("demo", &format!("note {index}"));
    }
    let notes = &lib.ledger()["demo"].learned_notes;
    assert_eq!(notes.len(), MAX_LEARNED_NOTES);
    assert_eq!(notes.first().unwrap(), "note 4");
    assert_eq!(notes.last().unwrap(), "note 13");
}

#[test]
fn pitfalls_show_last_error_then_newest_notes() {
    let (_dir, lib) = library();
    assert!(lib.pitfalls_summary("demo").is_none());
    for note in ["a", "b", "c"] {
        lib.record_note("demo", note);
    }
    lib.record_failure_lesson("demo", "boom");
    assert_eq!(
        lib.pitfalls_summary("DEMO").unwrap(),
        "Known pitfalls from past runs:\n- boom\n- c\n- b"
    );
}

#[test]
fn stats_report_orders_by_use() {
    let (_dir, lib) = library();
    assert_eq!(lib.format_stats(), NO_STATS);
    lib.record_use("rare");
    lib.record_use("busy");
    lib.record_use("busy");
    lib.record_revision("busy", "x");
    lib.record_failure_lesson("rare", "oops");
    assert_eq!(
        lib.format_stats(),
        "- busy: used 2x (0 succeeded, 0 failed), 1 revision(s)\n- rare: used 1x (0 succeeded, 0 failed), last error: oops"
    );
}

#[test]
fn crystallize_writes_frontmatter_and_sections() {
    let (_dir, lib) = library();
    let skill = LearnedSkill {
        description: "Finish a checkout safely".into(),
        tags: vec!["ecommerce".into(), "form".into()],
        steps: vec!["Open cart".into(), "Click pay".into()],
        verification: "Order id appears".into(),
        pitfalls: vec!["Do not retry pay twice".into()],
    };
    let path = lib.crystallize("Checkout Flow", &skill).unwrap();
    assert_eq!(path, lib.dir().join("checkout-flow.md"));
    let text = fs::read_to_string(&path).unwrap();
    for needle in [
        "---\nname: checkout-flow\n",
        "description: Finish a checkout safely",
        "tags: [ecommerce, form]",
        "learned: true",
        "1. Open cart",
        "2. Click pay",
        "## Verification\n- Order id appears",
        "## Pitfalls & Lessons\n- Do not retry pay twice",
    ] {
        assert!(text.contains(needle), "missing {needle:?} in:\n{text}");
    }
    assert!(lib.crystallize("../evil", &skill).is_err());
    assert!(lib.crystallize("  ", &skill).is_err());
}

#[test]
fn evolve_dedupes_lessons_and_patches_target() {
    let (_dir, lib) = library();
    fs::create_dir_all(lib.dir()).unwrap();
    let path = lib.dir().join("demo.md");
    fs::write(&path, "# Demo\nKlik tombol bayar.\n").unwrap();
    let out = evolve_skill_file(&path, "Tunggu dialog.", None, None).unwrap();
    assert!(out.ends_with("evolved (lesson recorded)."), "{out}");
    evolve_skill_file(&path, "Tunggu dialog.", None, None).unwrap();
    let text = fs::read_to_string(&path).unwrap();
    assert_eq!(text.matches("- Tunggu dialog.").count(), 1);
    let target = Some("Klik tombol bayar.");
    let out =
        evolve_skill_file(&path, "Cek total.", target, Some("Klik bayar, cek total.")).unwrap();
    assert!(out.ends_with("(patched + lesson recorded)."), "{out}");
    let text = fs::read_to_string(&path).unwrap();
    assert!(text.contains(
        "Klik bayar, cek total.\n\n## Learned Improvements\n- Cek total.\n- Tunggu dialog.\n"
    ));
    assert!(evolve_skill_file(&path, "x", Some("absent"), Some("y")).is_err());
    assert_eq!(
        evolve_skill_file(&path, "  ", None, None).unwrap_err(),
        "Lesson is empty."
    );
}

#[test]
fn patch_replaces_first_match_only() {
    let (_dir, lib) = library();
    fs::create_dir_all(lib.dir()).unwrap();
    let path = lib.dir().join("demo.md");
    fs::write(&path, "a a").unwrap();
    patch_skill_file(&path, "a", "b").unwrap();
    assert_eq!(fs::read_to_string(&path).unwrap(), "b a");
    let missing = patch_skill_file(&path, "zzz", "y").unwrap_err();
    assert_eq!(missing, "Target text not found in the skill file.");
    assert!(patch_skill_file(&lib.dir().join("none.md"), "a", "b").is_err());
}
