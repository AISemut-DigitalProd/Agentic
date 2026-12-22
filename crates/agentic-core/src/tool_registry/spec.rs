use std::collections::BTreeMap;

use serde_json::Value;

use crate::approval::Risk;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToolSource {
    Agent,
    Mcp,
    Browser,
}

impl ToolSource {
    pub fn label(self) -> &'static str {
        match self {
            ToolSource::Agent => "agent",
            ToolSource::Mcp => "mcp",
            ToolSource::Browser => "browser",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArgKind {
    String,
    Number,
    Integer,
    Boolean,
    Array,
    Object,
}

impl ArgKind {
    pub fn from_schema(name: &str) -> Option<Self> {
        match name {
            "string" => Some(ArgKind::String),
            "number" => Some(ArgKind::Number),
            "integer" => Some(ArgKind::Integer),
            "boolean" => Some(ArgKind::Boolean),
            "array" => Some(ArgKind::Array),
            "object" => Some(ArgKind::Object),
            _ => None,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            ArgKind::String => "string",
            ArgKind::Number => "number",
            ArgKind::Integer => "integer",
            ArgKind::Boolean => "boolean",
            ArgKind::Array => "array",
            ArgKind::Object => "object",
        }
    }

    pub fn accepts(self, value: &Value) -> bool {
        match self {
            ArgKind::String => value.is_string(),
            ArgKind::Number => value.is_number(),
            ArgKind::Integer => value.is_i64() || value.is_u64(),
            ArgKind::Boolean => value.is_boolean(),
            ArgKind::Array => value.is_array(),
            ArgKind::Object => value.is_object(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct ToolSpec {
    pub name: String,
    pub source: ToolSource,
    pub base_risk: Risk,
    pub required: Vec<String>,
    pub kinds: BTreeMap<String, ArgKind>,
    pub byte_limits: BTreeMap<String, usize>,
    pub reject_blank: bool,
    pub rejection_message: Option<String>,
}

impl ToolSpec {
    pub fn new(name: &str, source: ToolSource, base_risk: Risk) -> Self {
        Self {
            name: name.to_string(),
            source,
            base_risk,
            required: Vec::new(),
            kinds: BTreeMap::new(),
            byte_limits: BTreeMap::new(),
            reject_blank: false,
            rejection_message: None,
        }
    }

    pub fn require(mut self, fields: impl IntoIterator<Item = String>) -> Self {
        self.required.extend(fields);
        self
    }

    pub fn with_kind(mut self, field: &str, kind: ArgKind) -> Self {
        self.kinds.insert(field.to_string(), kind);
        self
    }

    pub fn with_byte_limit(mut self, field: &str, limit: usize) -> Self {
        self.byte_limits.insert(field.to_string(), limit);
        self
    }

    pub fn rejecting_blank(mut self) -> Self {
        self.reject_blank = true;
        self
    }

    pub fn with_rejection_message(mut self, message: &str) -> Self {
        self.rejection_message = Some(message.to_string());
        self
    }
}
