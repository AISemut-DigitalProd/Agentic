use std::time::Duration;

use agentic_core::llm::{
    ErrorKind, SseAccumulator, StreamDiagnostics, classify_error, effort_ladder,
    is_context_or_limit_error, reasoning_char_limit, short_text,
};

#[test]
fn ladder_steps_down_to_provider_default() {
    assert_eq!(
        effort_ladder(Some("max")),
        vec![Some("max"), Some("high"), Some("medium"), None]
    );
    assert_eq!(
        effort_ladder(Some("high")),
        vec![Some("high"), Some("medium"), None]
    );
    assert_eq!(effort_ladder(Some("low")), vec![Some("low"), None]);
    assert_eq!(effort_ladder(None), vec![None]);
}

#[test]
fn reasoning_limits_tighten_with_effort() {
    assert_eq!(reasoning_char_limit(Some("xhigh")), Some(20_000));
    assert_eq!(reasoning_char_limit(Some("high")), Some(35_000));
    assert_eq!(reasoning_char_limit(Some("medium")), Some(60_000));
    assert_eq!(reasoning_char_limit(Some("low")), None);
    assert_eq!(reasoning_char_limit(None), None);
}

#[test]
fn describe_includes_counts_transport_and_raw() {
    let mut diagnostics = StreamDiagnostics {
        finish_reason: "length".into(),
        reasoning_chars: 7,
        elapsed: Duration::from_millis(1500),
        transport_error: "connection reset".into(),
        ..Default::default()
    };
    diagnostics.push_raw("<html>gateway</html>");
    let text = diagnostics.describe("stream failed");
    assert!(text.starts_with("stream failed [finish_reason=length, reasoning_chars=7"));
    assert!(text.contains("elapsed_ms=1500"));
    assert!(text.contains("transport=\"connection reset\""));
    assert!(text.contains("<html>gateway</html>"));
    assert_eq!(short_text("abcdef", 3), "abc…");
}

#[test]
fn reasoning_only_stream_reports_detail() {
    let mut acc = SseAccumulator::new("m".into());
    acc.feed_line(r#"data: {"choices":[{"delta":{"reasoning_content":"thinking"}}]}"#)
        .unwrap();
    acc.feed_line(r#"data: {"choices":[{"delta":{},"finish_reason":"length"}]}"#)
        .unwrap();
    assert!(acc.reasoning_without_answer());
    assert!(acc.exceeds_reasoning_limit(Some(8)));
    assert!(!acc.exceeds_reasoning_limit(None));
    let err = acc.finish(true).unwrap_err();
    assert!(err.message.starts_with("reasoning only"));
    assert!(err.message.contains("finish_reason=length"));
    assert!(err.message.contains("reasoning_chars=8"));
}

#[test]
fn status_markers_ignore_digits_inside_longer_numbers() {
    assert!(!is_context_or_limit_error("empty stream [elapsed_ms=4130]"));
    assert!(is_context_or_limit_error("HTTP 413: too big"));
    assert_eq!(
        classify_error(0, "content_chars=15024"),
        ErrorKind::Transient
    );
    assert!(is_context_or_limit_error("rate limit 429"));
}
