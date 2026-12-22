use std::collections::BTreeMap;

const WILDCARD_PREFIX: &str = "*.";
const LABEL_SEPARATOR: char = '.';

#[derive(Debug, Clone, Default)]
pub struct EgressPolicy {
    allowed_hosts: BTreeMap<String, Vec<String>>,
}

impl EgressPolicy {
    pub fn allow(mut self, secret_name: &str, host_pattern: &str) -> Self {
        self.allowed_hosts
            .entry(secret_name.to_string())
            .or_default()
            .push(host_pattern.to_ascii_lowercase());
        self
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

fn matches(pattern: &str, host: &str) -> bool {
    let Some(suffix) = pattern.strip_prefix(WILDCARD_PREFIX) else {
        return pattern == host;
    };
    host.strip_suffix(suffix)
        .is_some_and(|rest| rest.ends_with(LABEL_SEPARATOR) && rest.len() > 1)
}
