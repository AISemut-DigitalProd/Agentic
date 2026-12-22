use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use super::policy::EgressPolicy;
use crate::settings::write_private;

pub struct EgressPolicyStore {
    path: PathBuf,
}

impl EgressPolicyStore {
    pub fn at(path: PathBuf) -> Self {
        Self { path }
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn load(&self) -> EgressPolicy {
        fs::read_to_string(&self.path)
            .ok()
            .and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or_default()
    }

    pub fn save(&self, policy: &EgressPolicy) -> io::Result<()> {
        if let Some(parent) = self.path.parent() {
            fs::create_dir_all(parent)?;
        }
        let text = serde_json::to_string_pretty(policy).map_err(io::Error::other)?;
        write_private(&self.path, &text)
    }

    pub fn set_hosts(&self, secret_name: &str, hosts: &[String]) -> io::Result<EgressPolicy> {
        let mut policy = self.load();
        policy.set_hosts(secret_name, hosts);
        self.save(&policy)?;
        Ok(policy)
    }

    pub fn revoke(&self, secret_name: &str) -> io::Result<EgressPolicy> {
        let mut policy = self.load();
        policy.revoke(secret_name);
        self.save(&policy)?;
        Ok(policy)
    }
}
