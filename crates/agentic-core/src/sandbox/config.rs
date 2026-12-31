use serde_json::Value;

const SANDBOX_KEY: &str = "sandbox";
const NETWORK_KEYS: [&str; 2] = ["sandbox_network", "sandboxNetwork"];
const BWRAP_MISSING: &str = "sandbox is required but bubblewrap (bwrap) is not usable here. Install bubblewrap, or set \"sandbox\": false on this entry to run it unsandboxed.";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Origin {
    Global,
    Project,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SandboxConfig {
    pub requested: Option<bool>,
    pub network: bool,
}

impl Default for SandboxConfig {
    fn default() -> Self {
        Self {
            requested: None,
            network: true,
        }
    }
}

impl SandboxConfig {
    pub fn parse(entry: &Value) -> Self {
        Self {
            requested: entry.get(SANDBOX_KEY).and_then(Value::as_bool),
            network: NETWORK_KEYS
                .iter()
                .find_map(|key| entry.get(*key).and_then(Value::as_bool))
                .unwrap_or(true),
        }
    }

    pub fn resolve(self, origin: Origin, bwrap_available: bool) -> Result<bool, String> {
        let enabled = self.requested.unwrap_or(origin == Origin::Project);
        if enabled && !bwrap_available {
            return Err(BWRAP_MISSING.into());
        }
        Ok(enabled)
    }
}
