use agentic_core::tools::describe_action;
use serde_json::json;

#[test]
fn write_file_describes_its_path() {
    let action = json!({"action": "write_file", "path": "ringkasan.md", "content": "isi"});
    assert_eq!(describe_action(&action), "path=ringkasan.md");
}

#[test]
fn mcp_call_describes_server_and_tool() {
    let action = json!({"action": "mcp", "server": "files", "tool": "read"});
    assert_eq!(describe_action(&action), "server=files tool=read");
}

#[test]
fn python_code_is_shown_on_one_line() {
    let action = json!({"action": "execute_python", "code": "a = 1\nprint(a)"});
    assert_eq!(describe_action(&action), "code=a = 1 print(a)");
}
