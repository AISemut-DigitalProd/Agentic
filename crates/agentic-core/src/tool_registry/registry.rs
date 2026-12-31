use std::collections::BTreeMap;
use std::sync::OnceLock;
use std::time::Duration;

use serde_json::Value;

use super::adapters::{mcp_server_specs, webmcp_spec};
use super::builtin::builtin_specs;
use super::coerce::repair_arguments;
use super::spec::{ToolSource, ToolSpec};
use super::validate::{Rejection, validate};
use crate::approval::{Approvals, AuditEntry, ConsentSpec, Risk, consent_spec};
use crate::mcp::McpTool;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Admission {
    Unregistered,
    Ready {
        risk: Risk,
        consent: Option<ConsentSpec>,
    },
    Rejected(Rejection),
}

#[derive(Debug, Clone, Default)]
pub struct ToolRegistry {
    specs: BTreeMap<String, ToolSpec>,
}

impl ToolRegistry {
    pub fn builtin() -> &'static ToolRegistry {
        static REGISTRY: OnceLock<ToolRegistry> = OnceLock::new();
        REGISTRY.get_or_init(|| {
            let mut registry = ToolRegistry::default();
            builtin_specs()
                .into_iter()
                .for_each(|spec| registry.register(spec));
            registry
        })
    }

    pub fn register(&mut self, spec: ToolSpec) {
        self.specs.insert(spec.name.clone(), spec);
    }

    pub fn register_mcp_tools(&mut self, server: &str, tools: &[McpTool]) {
        mcp_server_specs(server, tools)
            .into_iter()
            .for_each(|spec| self.register(spec));
    }

    pub fn register_webmcp_tool(&mut self, tool: &McpTool) {
        self.register(webmcp_spec(tool));
    }

    pub fn get(&self, name: &str) -> Option<&ToolSpec> {
        self.specs.get(name)
    }

    pub fn len(&self) -> usize {
        self.specs.len()
    }

    pub fn is_empty(&self) -> bool {
        self.specs.is_empty()
    }

    pub fn names_from(&self, source: ToolSource) -> Vec<&str> {
        self.specs
            .values()
            .filter(|spec| spec.source == source)
            .map(|spec| spec.name.as_str())
            .collect()
    }

    pub fn repair(&self, name: &str, action: &Value) -> Value {
        self.specs
            .get(name)
            .map_or_else(|| action.clone(), |spec| repair_arguments(spec, action))
    }

    pub fn admit(&self, name: &str, action: &Value) -> Admission {
        let Some(spec) = self.specs.get(name) else {
            return Admission::Unregistered;
        };
        if let Err(rejection) = validate(spec, action) {
            return Admission::Rejected(rejection);
        }
        let consent = consent_spec(name, action);
        let risk = consent
            .as_ref()
            .map_or(spec.base_risk, |consent| consent.risk);
        Admission::Ready { risk, consent }
    }

    pub fn audit_success(&self, approvals: &Approvals, name: &str, risk: Risk) {
        approvals.audit.record(AuditEntry {
            tool: name,
            risk,
            approved: false,
            ok: true,
            elapsed: Duration::ZERO,
        });
    }

    pub fn audit_rejection(&self, approvals: &Approvals, rejection: &Rejection) {
        let risk = self
            .specs
            .get(&rejection.tool)
            .map_or(Risk::Read, |spec| spec.base_risk);
        approvals.audit.record(AuditEntry {
            tool: &rejection.tool,
            risk,
            approved: false,
            ok: false,
            elapsed: Duration::ZERO,
        });
    }
}
