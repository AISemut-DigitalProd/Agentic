use serde_json::{Value, json};

use super::ports::PageView;
use crate::approval::ConsentRequest;
use crate::tools::{ACTION_KEY, describe_action};

const VIEW_BOUND_PREFIXES: [&str; 2] = ["browser.", "webmcp."];
const CODE_TOOLS: [&str; 3] = ["execute_python", "execute_rust", "run_script"];
const CODE_PREVIEW_CHARS: usize = 2000;

#[derive(Debug, Clone, PartialEq)]
pub struct PendingApproval {
    pub action: Value,
    pub request: ConsentRequest,
    pub view: Option<PageView>,
}

impl PendingApproval {
    pub fn is_view_bound(&self) -> bool {
        is_view_bound(&self.request.tool)
    }

    pub fn detail(&self) -> String {
        format!("{} ({})", describe_action(&self.action), self.request.host)
    }

    pub fn arguments_preview(&self) -> Value {
        let name = self.action[ACTION_KEY].as_str().unwrap_or_default();
        if !CODE_TOOLS.contains(&name) {
            return self.action.get("arguments").cloned().unwrap_or(Value::Null);
        }
        let Some(code) = self.action["code"].as_str() else {
            return Value::Null;
        };
        let mut chars = code.chars();
        let preview: String = chars.by_ref().take(CODE_PREVIEW_CHARS).collect();
        json!({"code": preview, "truncated": chars.next().is_some()})
    }
}

pub fn is_view_bound(tool: &str) -> bool {
    VIEW_BOUND_PREFIXES
        .iter()
        .any(|prefix| tool.starts_with(prefix))
}
