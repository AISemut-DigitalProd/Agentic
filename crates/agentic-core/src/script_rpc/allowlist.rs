use crate::approval::Risk;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ToolPolicy {
    pub risk: Risk,
    pub takes_url: bool,
}

const BROWSER_READ_TOOLS: [&str; 3] = ["open_tab", "navigate", "web_extract"];
const BROWSER_WRITE_TOOLS: [&str; 3] = ["click_mark", "click", "type_mark"];
const FILE_READ_TOOLS: [&str; 2] = ["read_file", "list_dir"];

pub fn allowlisted_tools() -> Vec<&'static str> {
    [
        BROWSER_READ_TOOLS.as_slice(),
        BROWSER_WRITE_TOOLS.as_slice(),
        FILE_READ_TOOLS.as_slice(),
    ]
    .concat()
}

pub fn tool_policy(tool: &str) -> Option<ToolPolicy> {
    if BROWSER_READ_TOOLS.contains(&tool) {
        return Some(policy(Risk::Read, true));
    }
    if BROWSER_WRITE_TOOLS.contains(&tool) {
        return Some(policy(Risk::Write, false));
    }
    FILE_READ_TOOLS
        .contains(&tool)
        .then(|| policy(Risk::Read, false))
}

fn policy(risk: Risk, takes_url: bool) -> ToolPolicy {
    ToolPolicy { risk, takes_url }
}
