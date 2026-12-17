use agentic_core::output::{
    AgentOutput, MAX_ARTIFACT_BYTES, merge_append_html, normalize_output_slug, remove_output,
    upsert_output,
};

fn card(id: &str, title: &str) -> AgentOutput {
    AgentOutput {
        id: id.into(),
        title: title.into(),
        kind: "html".into(),
        url: String::new(),
        path: String::new(),
        summary: String::new(),
        slug: String::new(),
        revision: 1,
    }
}

#[test]
fn slugs_are_lowercase_dashed_and_never_empty() {
    assert_eq!(
        normalize_output_slug("  Q4 -- Sales Deck! "),
        "q4-sales-deck"
    );
    assert_eq!(normalize_output_slug("!!!"), "artifact");
    assert_eq!(normalize_output_slug("snake_case"), "snake_case");
}

#[test]
fn upserting_the_same_slug_keeps_the_id_and_bumps_the_revision() {
    let mut outputs = Vec::new();
    let first = upsert_output(&mut outputs, card("a", "Deck"));
    let second = upsert_output(&mut outputs, card("b", "deck"));
    let other = upsert_output(&mut outputs, card("c", "Other"));
    assert_eq!((first.revision, second.revision, other.revision), (1, 2, 1));
    assert_eq!(second.id, "a");
    assert_eq!(outputs.len(), 2);
    assert_eq!(
        remove_output(&mut outputs, "a").map(|o| o.title),
        Some("deck".into())
    );
    assert_eq!(remove_output(&mut outputs, "a"), None);
}

#[test]
fn appends_insert_body_content_before_the_closing_body_tag() {
    let merged = merge_append_html(
        "<html><body><h1>A</h1></BODY></html>",
        "<!doctype html><html><body class=x><h2>B</h2></body></html>",
    )
    .unwrap();
    assert_eq!(merged, "<html><body><h1>A</h1>\n<h2>B</h2>\n</BODY></html>");
    assert_eq!(
        merge_append_html("<p>a</p>", "<p>b</p>").unwrap(),
        "<p>a</p>\n<p>b</p>"
    );
}

#[test]
fn appends_past_the_artifact_ceiling_are_rejected() {
    let big = "x".repeat(MAX_ARTIFACT_BYTES);
    let error = merge_append_html(&big, "<p>more</p>").unwrap_err();
    assert!(error.starts_with("append would exceed the 2 MiB artifact ceiling"));
}
