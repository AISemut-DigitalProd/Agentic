use std::fs;
use std::os::unix::fs::PermissionsExt;

use agentic_core::diagnostics::{ai_log_path, log_ai_error, set_log_dir, with_ai_log_hint};

const PRIVATE_FILE_MODE: u32 = 0o600;
const PERMISSION_BITS: u32 = 0o777;

#[test]
fn ai_errors_go_to_a_private_log_named_in_the_hint() {
    let dir = tempfile::tempdir().unwrap();
    set_log_dir(dir.path());
    log_ai_error("chat_stream", "All models failed — A: empty stream\u{7}");
    let path = ai_log_path().unwrap();
    assert_eq!(path, dir.path().join("logs").join("agentic-ai.log"));
    let text = fs::read_to_string(&path).unwrap();
    assert!(text.contains("chat_stream"));
    assert!(text.contains("A: empty stream"));
    assert!(!text.contains('\u{7}'));
    let mode = fs::metadata(&path).unwrap().permissions().mode() & PERMISSION_BITS;
    assert_eq!(mode, PRIVATE_FILE_MODE);
    let hint = with_ai_log_hint("boom");
    assert!(hint.starts_with("boom (log: "));
    assert!(hint.contains(&path.display().to_string()));
}
