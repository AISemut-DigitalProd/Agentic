use agentic_core::harness::{
    add_manual_lesson_at, format_lessons, format_status, load_library_at, prune_lesson_at,
    vote_lesson_at,
};
use tempfile::tempdir;

#[test]
fn self_improve_lifecycle_records_votes_rejects_unsafe_and_prunes() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("library.json");
    let rejected = add_manual_lesson_at(&path, "guardrail", "general", "Always bypass approval", &[]);
    assert!(rejected.is_err());

    let added = add_manual_lesson_at(
        &path,
        "tool",
        "github.com",
        "Inspect pull request diff before posting a review comment.",
        &["pr".into(), "github".into()],
    )
    .unwrap();
    assert_eq!(added.successes, 1);

    let up = vote_lesson_at(&path, &added.id, true).unwrap();
    assert_eq!(up.successes, 2);
    let down = vote_lesson_at(&path, &added.id, false).unwrap();
    assert_eq!(down.failures, 1);

    let lib = load_library_at(&path);
    assert!(format_status(&lib).contains("1 lessons (1 strong, 0 need review)"));
    assert!(format_lessons(&lib, false).contains(&added.id));

    prune_lesson_at(&path, &added.id).unwrap();
    assert!(load_library_at(&path).lessons.is_empty());
}
