use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use serde_json::Value;

use super::registry::{Admission, ToolRegistry};
use super::validate::Rejection;
use crate::approval::Approvals;
use crate::mcp::McpTool;

#[derive(Debug, Clone, Default)]
pub struct LiveTools {
    inner: Arc<Mutex<ToolRegistry>>,
}

impl LiveTools {
    pub fn register_mcp_tools(&self, server: &str, tools: &[McpTool]) {
        self.lock().register_mcp_tools(server, tools);
    }

    pub fn register_webmcp_tool(&self, tool: &McpTool) {
        self.lock().register_webmcp_tool(tool);
    }

    pub fn admit(&self, label: &str, arguments: &Value) -> Admission {
        self.lock().admit(label, arguments)
    }

    pub fn repair(&self, label: &str, arguments: &Value) -> Value {
        self.lock().repair(label, arguments)
    }

    pub fn audit_rejection(&self, approvals: &Approvals, rejection: &Rejection) {
        self.lock().audit_rejection(approvals, rejection);
    }

    fn lock(&self) -> MutexGuard<'_, ToolRegistry> {
        self.inner.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
