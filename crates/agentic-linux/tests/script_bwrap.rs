use agentic_core::approval::{Approvals, ConsentRequest, Grants};
use agentic_core::code::CancelFlag;
use agentic_core::script_rpc::{
    ApprovalPort, Dispatcher, ScriptLauncher, ToolHost, run_script_session,
};
use agentic_linux::sandbox::Availability;
use agentic_linux::script::LinuxScriptLauncher;
use serde_json::{Value, json};
use tempfile::TempDir;

const TIMEOUT_SECS: u64 = 20;
const FILE_TEXT: &str = "hello from host";

struct EchoHost;

impl ToolHost for EchoHost {
    fn call(&mut self, _tool: &str, args: &Value) -> Result<Value, String> {
        Ok(json!({ "text": FILE_TEXT, "path": args["path"] }))
    }
}

struct Approver;

impl ApprovalPort for Approver {
    fn confirm(&mut self, _request: &ConsentRequest) -> bool {
        true
    }
}

#[test]
fn script_in_bwrap_calls_tool_over_rpc() {
    if !Availability::probe().bwrap {
        return;
    }
    let work = TempDir::new().unwrap();
    let cancel = CancelFlag::default();
    let mut process =
        LinuxScriptLauncher::new().launch(work.path().to_path_buf(), TIMEOUT_SECS, &cancel);
    let approvals = Approvals::default();
    let mut dispatcher = Dispatcher::new(EchoHost, Approver, &approvals, Grants::default());
    let source = "reply = tool('read_file', path='a.txt')\nprint('got', reply['text'])";
    let run = run_script_session(&mut process, &mut dispatcher, "python", source);
    assert_eq!(run.calls, 1);
    assert!(
        run.output.contains(&format!("got {FILE_TEXT}")),
        "{}",
        run.output
    );
    assert!(run.error.is_none(), "{:?}", run.error);
}

#[test]
fn script_in_bwrap_has_no_network() {
    if !Availability::probe().bwrap {
        return;
    }
    let work = TempDir::new().unwrap();
    let cancel = CancelFlag::default();
    let mut process =
        LinuxScriptLauncher::new().launch(work.path().to_path_buf(), TIMEOUT_SECS, &cancel);
    let approvals = Approvals::default();
    let mut dispatcher = Dispatcher::new(EchoHost, Approver, &approvals, Grants::default());
    let source = "import socket\ntry:\n    socket.create_connection(('1.1.1.1', 80), 2)\n    print('online')\nexcept OSError:\n    print('offline')";
    let run = run_script_session(&mut process, &mut dispatcher, "python", source);
    assert!(run.output.contains("offline"), "{}", run.output);
}
