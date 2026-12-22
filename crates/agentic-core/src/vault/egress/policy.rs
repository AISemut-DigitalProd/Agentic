use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

const WILDCARD_PREFIX: &str = "*.";
const LABEL_SEPARATOR: char = '.';

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct EgressPolicy {
    allowed_hosts: BTreeMap<String, Vec<String>>,
}

impl EgressPolicy {
    pub fn allow(mut self, secret_name: &str, host_pattern: &str) -> Self {
        let hosts = self
            .allowed_hosts
            .entry(secret_name.to_string())
            .or_default();
        let pattern = normalize(host_pattern);
        if !pattern.is_empty() && !hosts.contains(&pattern) {
            hosts.push(pattern);
        }
        self
    }

    pub fn set_hosts(&mut self, secret_name: &str, host_patterns: &[String]) {
        self.allowed_hosts.remove(secret_name);
        if host_patterns.is_empty() {
            return;
        }
        let rebuilt = host_patterns
            .iter()
            .fold(std::mem::take(self), |policy, pattern| {
                policy.allow(secret_name, pattern)
            });
        *self = rebuilt;
    }

    pub fn revoke(&mut self, secret_name: &str) {
        self.allowed_hosts.remove(secret_name);
    }

    pub fn rules(&self) -> &BTreeMap<String, Vec<String>> {
        &self.allowed_hosts
    }

    pub fn secret_names(&self) -> impl Iterator<Item = &str> {
        self.allowed_hosts.keys().map(String::as_str)
    }

    pub fn is_allowed(&self, secret_name: &str, host: &str) -> bool {
        let host = host.to_ascii_lowercase();
        self.allowed_hosts
            .get(secret_name)
            .is_some_and(|patterns| patterns.iter().any(|pattern| matches(pattern, &host)))
    }
}

fn normalize(host_pattern: &str) -> String {
    host_pattern.trim().to_ascii_lowercase()
}

fn matches(pattern: &str, host: &str) -> bool {
    let Some(suffix) = pattern.strip_prefix(WILDCARD_PREFIX) else {
        return pattern == host;
    };
    host.strip_suffix(suffix)
        .is_some_and(|rest| rest.ends_with(LABEL_SEPARATOR) && rest.len() > 1)
}
