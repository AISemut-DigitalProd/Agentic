use agentic_core::script_rpc::{
    LINE_TOO_LONG, MALFORMED_LINE, MAX_REQUEST_LINE_BYTES, RpcResponse, parse_request, tool_policy,
};
use serde_json::json;

#[test]
fn parses_a_valid_request() {
    let request =
        parse_request(r#"{"id":7,"tool":"open_tab","args":{"url":"https://a.test"}}"#).unwrap();
    assert_eq!(request.id, 7);
    assert_eq!(request.tool, "open_tab");
}

#[test]
fn rejects_garbage_and_oversized_lines() {
    assert_eq!(parse_request("{").unwrap_err(), MALFORMED_LINE);
    let long = "x".repeat(MAX_REQUEST_LINE_BYTES + 1);
    assert_eq!(parse_request(&long).unwrap_err(), LINE_TOO_LONG);
}

#[test]
fn response_serializes_only_one_outcome() {
    let ok = RpcResponse::success(1, json!("v")).encode();
    assert_eq!(ok, r#"{"id":1,"ok":"v"}"#);
    let failure = RpcResponse::failure(2, "no").encode();
    assert_eq!(failure, r#"{"id":2,"error":"no"}"#);
}

#[test]
fn allowlist_excludes_shell_and_write_files() {
    assert!(tool_policy("open_tab").is_some());
    assert!(tool_policy("read_file").is_some());
    assert!(tool_policy("write_file").is_none());
    assert!(tool_policy("run_shell").is_none());
}
