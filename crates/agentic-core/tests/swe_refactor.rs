use agentic_core::swe::{
    FileEditOp, apply_multi_patch, build_repo_map, condense_error_digest, detect_verify_profile,
    format_repo_map, run_verify_cmd,
};
use tempfile::tempdir;

#[test]
fn repo_map_and_verify_profile_work() {
    let dir = tempdir().unwrap();
    let ws = dir.path();
    std::fs::write(ws.join("AGENTS.md"), "# Project Rules\nKeep modules small.\n").unwrap();
    std::fs::write(ws.join("Cargo.toml"), "[package]\nname = \"demo\"\n").unwrap();
    std::fs::create_dir_all(ws.join("src")).unwrap();
    std::fs::write(
        ws.join("src/lib.rs"),
        "pub struct Engine;\npub fn compute_score(x: i32) -> i32 { x * 2 }\n",
    )
    .unwrap();

    let report = build_repo_map(ws, Some("compute_score"), 50, 10);
    assert_eq!(report.manifests.len(), 2);
    assert_eq!(report.files.len(), 1);
    assert!(report.files[0].symbols.iter().any(|s| s.contains("compute_score")));
    assert!(!report.references.is_empty());
    assert!(format_repo_map(&report).contains("compute_score"));

    let profile = detect_verify_profile(ws);
    assert_eq!(profile.ecosystem, "rust");
    assert!(profile.test_cmd.contains("CARGO_BUILD_JOBS=2"));

    let ok = run_verify_cmd(ws, "echo verified-ok", 10);
    assert!(ok.ok);
    let fail = run_verify_cmd(ws, "echo 'error[E0308]: mismatched types' >&2; exit 1", 10);
    assert!(!fail.ok);
    assert!(fail.digest.contains("E0308"));
    assert!(condense_error_digest("ok\nAssertion failed: x == 2\n").contains("Assertion"));
}

#[test]
fn multi_patch_applies_atomically_and_aborts_cleanly_on_error() {
    let dir = tempdir().unwrap();
    let ws = dir.path();
    std::fs::write(ws.join("a.rs"), "fn alpha() -> i32 { 1 }\n").unwrap();
    std::fs::write(ws.join("b.rs"), "fn beta() -> i32 { 2 }\n").unwrap();

    let bad = apply_multi_patch(
        ws,
        &[
            FileEditOp::Replace {
                path: "a.rs".into(),
                find: "1".into(),
                replace: "10".into(),
                replace_all: false,
            },
            FileEditOp::Replace {
                path: "b.rs".into(),
                find: "DOES_NOT_EXIST".into(),
                replace: "99".into(),
                replace_all: false,
            },
        ],
    );
    assert!(bad.is_err());
    assert_eq!(std::fs::read_to_string(ws.join("a.rs")).unwrap(), "fn alpha() -> i32 { 1 }\n");

    let good = apply_multi_patch(
        ws,
        &[
            FileEditOp::Replace {
                path: "a.rs".into(),
                find: "1".into(),
                replace: "10".into(),
                replace_all: false,
            },
            FileEditOp::Create {
                path: "c.rs".into(),
                content: "fn gamma() -> i32 { 3 }\n".into(),
                overwrite: false,
            },
            FileEditOp::Rename { from: "b.rs".into(), to: "b_renamed.rs".into() },
        ],
    )
    .unwrap();
    assert_eq!(good.files_changed, 4);
    assert_eq!(std::fs::read_to_string(ws.join("a.rs")).unwrap(), "fn alpha() -> i32 { 10 }\n");
    assert!(!ws.join("b.rs").exists());
    assert_eq!(std::fs::read_to_string(ws.join("b_renamed.rs")).unwrap(), "fn beta() -> i32 { 2 }\n");
    assert_eq!(std::fs::read_to_string(ws.join("c.rs")).unwrap(), "fn gamma() -> i32 { 3 }\n");
}
