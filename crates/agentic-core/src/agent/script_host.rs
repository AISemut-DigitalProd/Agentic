use serde_json::{Value, json};

use crate::approval::ConsentRequest;
use crate::files::FileTools;
use crate::script_rpc::{ApprovalPort, ToolHost};

const READ_FILE: &str = "read_file";
const LIST_DIR: &str = "list_dir";
const PATH_ARG: &str = "path";
const START_LINE_ARG: &str = "start_line";
const END_LINE_ARG: &str = "end_line";
const TEXT_KEY: &str = "text";
pub(super) const FILE_TOOLS: [&str; 2] = [READ_FILE, LIST_DIR];
const NOT_BRIDGED: &str = "tool is not available to scripts yet";

pub(super) struct FileToolHost {
    files: FileTools,
}

impl FileToolHost {
    pub(super) fn new(files: FileTools) -> Self {
        Self { files }
    }
}

fn line_arg(args: &Value, key: &str) -> Option<usize> {
    args[key]
        .as_u64()
        .and_then(|line| usize::try_from(line).ok())
}

impl ToolHost for FileToolHost {
    fn call(&mut self, tool: &str, args: &Value) -> Result<Value, String> {
        let path = args[PATH_ARG].as_str().unwrap_or_default();
        let text = match tool {
            READ_FILE => self.files.read_file(
                path,
                line_arg(args, START_LINE_ARG),
                line_arg(args, END_LINE_ARG),
            ),
            LIST_DIR => self.files.list_dir(path),
            _ => Err(NOT_BRIDGED.to_string()),
        }?;
        Ok(json!({ TEXT_KEY: text }))
    }
}

pub(super) struct DenyApprover;

impl ApprovalPort for DenyApprover {
    fn confirm(&mut self, _request: &ConsentRequest) -> bool {
        false
    }
}
