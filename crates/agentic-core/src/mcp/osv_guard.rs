use std::sync::Arc;

use serde_json::{Value, json};

use super::osv_cache::OsvCache;
use super::osv_package::{PackageRef, extract_package};
use super::osv_port::OsvPort;
use super::server::McpServer;

const MALWARE_PREFIX: &str = "MAL-";
const MAX_LISTED_ADVISORIES: usize = 3;
const SUMMARY_CHARS: usize = 100;

pub type BlockListener = Arc<dyn Fn(&str, &str) + Send + Sync>;

pub struct OsvGuard {
    port: Arc<dyn OsvPort>,
    cache: OsvCache,
    on_block: Option<BlockListener>,
}

fn cache_key(package: &PackageRef) -> String {
    format!(
        "{}:{}:{}",
        package.ecosystem.osv_name(),
        package.name,
        package.version.as_deref().unwrap_or_default()
    )
}

fn request_body(package: &PackageRef) -> Value {
    let mut body = json!({
        "package": {"name": package.name, "ecosystem": package.ecosystem.osv_name()},
    });
    if let Some(version) = &package.version {
        body["version"] = json!(version);
    }
    body
}

fn blocked_message(package: &PackageRef, advisories: &[&Value]) -> String {
    let ids: Vec<&str> = advisories
        .iter()
        .take(MAX_LISTED_ADVISORIES)
        .filter_map(|advisory| advisory["id"].as_str())
        .collect();
    let summaries: Vec<String> = advisories
        .iter()
        .take(MAX_LISTED_ADVISORIES)
        .filter_map(|advisory| advisory["summary"].as_str())
        .map(|summary| summary.chars().take(SUMMARY_CHARS).collect())
        .collect();
    format!(
        "BLOCKED: Package '{}' ({}) has known malware advisories: {}. Details: {}",
        package.name,
        package.ecosystem.osv_name(),
        ids.join(", "),
        summaries.join("; ")
    )
}

fn malware_verdict(package: &PackageRef, response: &Value) -> Option<String> {
    let advisories: Vec<&Value> = response["vulns"]
        .as_array()?
        .iter()
        .filter(|vuln| {
            vuln["id"]
                .as_str()
                .is_some_and(|id| id.starts_with(MALWARE_PREFIX))
        })
        .collect();
    (!advisories.is_empty()).then(|| blocked_message(package, &advisories))
}

impl OsvGuard {
    pub fn new(port: Arc<dyn OsvPort>, cache: OsvCache) -> Self {
        Self {
            port,
            cache,
            on_block: None,
        }
    }

    pub fn with_block_listener(mut self, listener: BlockListener) -> Self {
        self.on_block = Some(listener);
        self
    }

    fn settle(&self, server: &McpServer, verdict: Option<String>) -> Result<(), String> {
        let Some(message) = verdict else {
            return Ok(());
        };
        if let Some(listener) = &self.on_block {
            listener(&server.name, &message);
        }
        Err(message)
    }

    pub async fn check(&self, server: &McpServer) -> Result<(), String> {
        let Some(command) = server.command.as_deref() else {
            return Ok(());
        };
        let Some(package) = extract_package(command, &server.args) else {
            return Ok(());
        };
        let key = cache_key(&package);
        if let Some(cached) = self.cache.get(&key) {
            return self.settle(server, cached);
        }
        let Ok(response) = self.port.query(&request_body(&package)).await else {
            return Ok(());
        };
        let verdict = malware_verdict(&package, &response);
        self.cache.put(&key, verdict.as_deref());
        self.settle(server, verdict)
    }
}
