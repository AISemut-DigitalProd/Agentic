use agentic_core::safety::{mask_secret, redact_secrets};

#[test]
fn short_values_are_fully_masked() {
    assert_eq!(mask_secret("short"), "***");
    assert_eq!(mask_secret(""), "***");
}

#[test]
fn long_values_keep_head_and_tail() {
    assert_eq!(mask_secret("abcdef0123456789WXYZ"), "abcdef...WXYZ");
}

#[test]
fn redacts_prefixed_tokens() {
    let output = redact_secrets("key is sk-abcdefghijklmnopqrstuvwxyz1234 ok");
    assert!(output.contains("sk-abc...1234"));
    assert!(!output.contains("abcdefghijklmnopqrstuvwxyz"));
}

#[test]
fn redacts_github_tokens_fully_when_short() {
    let output = redact_secrets("ghp_abcdefghij");
    assert_eq!(output, "***");
}

#[test]
fn redacts_env_assignments() {
    let output = redact_secrets("export API_TOKEN=supersecretvalue12345678");
    assert_eq!(output, "export API_TOKEN=supers...5678");
}

#[test]
fn redacts_authorization_header() {
    let output = redact_secrets("Authorization: Bearer abcdefghijklmnopqrstuvwxyz");
    assert!(output.starts_with("Authorization: Bearer abcdef..."));
}

#[test]
fn redacts_json_fields() {
    let output = redact_secrets(r#"{"password": "hunter2"}"#);
    assert_eq!(output, r#"{"password": "***"}"#);
}

#[test]
fn redacts_private_key_blocks() {
    let text = "x\n-----BEGIN RSA PRIVATE KEY-----\nabc\n-----END RSA PRIVATE KEY-----\ny";
    assert_eq!(redact_secrets(text), "x\n[REDACTED PRIVATE KEY]\ny");
}

#[test]
fn leaves_plain_text_untouched() {
    let text = "nothing secret here, just a skeleton-key idea";
    assert_eq!(redact_secrets(text), text);
}

#[test]
fn redacts_bearer_tokens_and_jwts_outside_headers() {
    let bearer = redact_secrets("curl -H 'x: Bearer abcdefghijklmnop1234567890'");
    assert!(!bearer.contains("abcdefghijklmnop1234567890"));
    let jwt = "eyJhbGciOiJIUzI1NiJ9.eyJzdWIiOiIxMjM0NTY3ODkwIn0.abcdefghijklmnop";
    assert!(!redact_secrets(&format!("token {jwt}")).contains(jwt));
    let aws = redact_secrets("key AKIAABCDEFGHIJKLMNOP end");
    assert!(!aws.contains("AKIAABCDEFGHIJKLMNOP"));
}
