use serde_json::Value;

use crate::approval::ConsentRequest;

pub trait ScriptProcess {
    fn spawn(&mut self, language: &str, source: &str) -> Result<(), String>;
    fn send_line(&mut self, line: &str) -> Result<(), String>;
    fn recv_line(&mut self) -> Option<String>;
    fn finish(&mut self) -> String;
}

pub trait ToolHost {
    fn call(&mut self, tool: &str, args: &Value) -> Result<Value, String>;
}

pub trait ApprovalPort {
    fn confirm(&mut self, request: &ConsentRequest) -> bool;
}
