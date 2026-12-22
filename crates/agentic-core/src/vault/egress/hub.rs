use std::collections::BTreeMap;
use std::io;
use std::sync::Arc;

use super::policy::EgressPolicy;
use super::policy_store::EgressPolicyStore;
use super::source::CachedVaultSource;
use super::swapper::EgressSwapper;
use crate::settings::AppPaths;
use crate::vault::Vault;

pub struct EgressHub {
    source: Arc<CachedVaultSource>,
    store: EgressPolicyStore,
}

impl EgressHub {
    pub fn for_paths(paths: &AppPaths) -> Self {
        let vault = Arc::new(Vault::for_paths(paths));
        Self::new(vault, EgressPolicyStore::at(paths.egress_policy_file()))
    }

    pub fn new(vault: Arc<Vault>, store: EgressPolicyStore) -> Self {
        Self {
            source: Arc::new(CachedVaultSource::new(vault)),
            store,
        }
    }

    pub fn swapper(&self) -> EgressSwapper {
        EgressSwapper::new(self.source.clone(), self.store.load())
    }

    pub fn invalidate_vault(&self) {
        self.source.invalidate();
    }

    pub fn rules(&self) -> BTreeMap<String, Vec<String>> {
        self.store.load().rules().clone()
    }

    pub fn set_hosts(&self, secret_name: &str, hosts: &[String]) -> io::Result<EgressPolicy> {
        self.store.set_hosts(secret_name, hosts)
    }

    pub fn revoke(&self, secret_name: &str) -> io::Result<EgressPolicy> {
        self.store.revoke(secret_name)
    }
}
