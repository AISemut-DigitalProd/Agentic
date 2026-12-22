use crate::pet::{Bubble, Expression, format_agent_bubble};

const LIMIT: usize = 220;

fn bubble(line: &str) -> Bubble {
    format_agent_bubble(line).expect("line should produce a bubble")
}

#[test]
fn every_prefix_maps_to_its_expression() {
    let cases = [
        ("✓", Expression::Jump),
        ("❓", Expression::Surprised),
        ("✕", Expression::Nervous),
        ("▶", Expression::Wink),
        ("🔌", Expression::Wink),
        ("💬", Expression::Smile),
        ("⏸", Expression::Tired),
        ("⏳", Expression::Tired),
        ("⚠", Expression::Nervous),
    ];
    for (prefix, expression) in cases {
        let result = bubble(&format!("  {prefix}   done here  "));
        assert_eq!(result.text, "done here");
        assert_eq!(result.expression, expression);
    }
}

#[test]
fn noisy_and_empty_lines_are_filtered() {
    for line in ["", "   ", "🤖 thinking", "↻ Auto-Continuing", "You: hi"] {
        assert_eq!(format_agent_bubble(line), None);
    }
}

#[test]
fn empty_after_prefix_is_filtered() {
    assert_eq!(format_agent_bubble("✓"), None);
    assert_eq!(format_agent_bubble("⏸   "), None);
}

#[test]
fn special_phrases_keep_their_text() {
    let helper = bubble("Running a local Rust helper…");
    assert_eq!(helper.text, "Running a local Rust helper…");
    assert_eq!(helper.expression, Expression::Coding);
    let no_models = bubble("No AI models configured. Open Settings.");
    assert_eq!(no_models.text, "No AI models configured. Open Settings.");
    assert_eq!(no_models.expression, Expression::Sad);
}

#[test]
fn unknown_lines_fall_back_to_smile() {
    let result = bubble("Hello there");
    assert_eq!(result.text, "Hello there");
    assert_eq!(result.expression, Expression::Smile);
}

#[test]
fn long_multibyte_text_is_cut_by_chars() {
    let result = bubble(&format!("✓ {}", "é".repeat(LIMIT + 30)));
    assert_eq!(result.text.chars().count(), LIMIT + 1);
    assert!(result.text.ends_with('…'));
    assert!(result.text.starts_with("éé"));
}

#[test]
fn text_at_the_limit_is_not_cut() {
    let result = bubble(&"é".repeat(LIMIT));
    assert_eq!(result.text.chars().count(), LIMIT);
    assert!(!result.text.ends_with('…'));
}

#[test]
fn expression_serializes_lowercase() {
    let json = serde_json::to_string(&bubble("✓ ok")).unwrap();
    assert_eq!(json, r#"{"text":"ok","expression":"jump"}"#);
}
