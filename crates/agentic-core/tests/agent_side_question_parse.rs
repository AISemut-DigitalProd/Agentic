use agentic_core::agent::parse_side_question;

#[test]
fn command_with_question_returns_trimmed_question() {
    assert_eq!(
        parse_side_question("/btw what is the capital?"),
        Some("what is the capital?")
    );
    assert_eq!(parse_side_question("  /btw   hi  "), Some("hi"));
    assert_eq!(parse_side_question("/btw\nmultiline"), Some("multiline"));
}

#[test]
fn bare_command_yields_empty_question() {
    assert_eq!(parse_side_question("/btw"), Some(""));
    assert_eq!(parse_side_question("/btw   "), Some(""));
}

#[test]
fn ordinary_text_is_not_a_side_question() {
    assert_eq!(parse_side_question("open example.com"), None);
    assert_eq!(parse_side_question("/btwx hello"), None);
    assert_eq!(parse_side_question("please /btw later"), None);
    assert_eq!(parse_side_question(""), None);
}
