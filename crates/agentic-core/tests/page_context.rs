use agentic_core::agent::{page_context_message, page_fingerprint};

#[test]
fn page_context_wraps_raw_snapshot_in_untrusted_fence() {
    let msg = page_context_message(r#"{"url":"https://e.dev"}"#);
    assert_eq!(msg["role"], "user");
    assert_eq!(
        msg["content"],
        "<untrusted_page>\nPage context: {\"url\":\"https://e.dev\"}\n</untrusted_page>"
    );
}

#[test]
fn fingerprint_reads_fp_or_none() {
    assert_eq!(
        page_fingerprint(r#"{"fp":"u|1|2|input|hi"}"#).as_deref(),
        Some("u|1|2|input|hi")
    );
    assert_eq!(page_fingerprint("not json"), None);
}

#[test]
fn empty_snapshot_still_builds_a_fenced_message() {
    let msg = page_context_message("");
    assert_eq!(
        msg["content"],
        "<untrusted_page>\nPage context: \n</untrusted_page>"
    );
}
