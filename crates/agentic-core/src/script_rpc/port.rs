use std::path::PathBuf;

use serde_json::Value;

use crate::approval::ConsentRequest;
use crate::code::CancelFlag;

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

pub trait ScriptLauncher: Send + Sync {
    fn launch(
        &self,
        work_dir: PathBuf,
        timeout_secs: u64,
        cancel: &CancelFlag,
    ) -> Box<dyn ScriptProcess + Send>;
}

impl<T: ScriptProcess + ?Sized> ScriptProcess for Box<T> {
    fn spawn(&mut self, language: &str, source: &str) -> Result<(), String> {
        (**self).spawn(language, source)
    }

    fn send_line(&mut self, line: &str) -> Result<(), String> {
        (**self).send_line(line)
    }

    fn recv_line(&mut self) -> Option<String> {
        (**self).recv_line()
    }

    fn finish(&mut self) -> String {
        (**self).finish()
    }
}
