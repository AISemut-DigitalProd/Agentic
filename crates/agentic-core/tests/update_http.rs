use agentic_core::update::{PrefetchedRelease, UpdateStatus, check_for_update, parse_release_json};

#[test]
fn parses_tag_and_notes_and_trims_prefix() {
    let release = parse_release_json(r#"{"tag_name":"v1.4.0","body":"fixes"}"#).unwrap();
    assert_eq!(release.version, "1.4.0");
    assert_eq!(release.notes, "fixes");
}

#[test]
fn missing_body_gives_empty_notes() {
    let release = parse_release_json(r#"{"tag_name":"2.0.0"}"#).unwrap();
    assert_eq!(release.notes, "");
}

#[test]
fn rejects_bad_payloads() {
    assert!(parse_release_json("not json").is_err());
    assert!(parse_release_json(r#"{"tag_name":"v"}"#).is_err());
}

#[test]
fn prefetched_release_drives_update_check() {
    let release = parse_release_json(r#"{"tag_name":"v1.4.0"}"#).unwrap();
    let source = PrefetchedRelease(release);
    assert!(matches!(
        check_for_update(&source, "1.3.0").unwrap(),
        UpdateStatus::UpdateAvailable(_)
    ));
    assert_eq!(
        check_for_update(&source, "1.4.0").unwrap(),
        UpdateStatus::UpToDate
    );
}
