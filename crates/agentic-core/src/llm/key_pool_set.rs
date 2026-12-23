use std::collections::BTreeMap;
use std::fmt;
use std::sync::{Arc, Mutex};
use std::time::Instant;

use serde::{Deserialize, Serialize};

use super::key_pool::KeyPool;
use super::key_rotation::{SharedKeyPool, lock_pool};
use super::key_status::KeyStatus;
use super::key_view::KeyView;
use super::model_spec::ModelSpec;
use crate::settings::Secrets;
use crate::vault::Vault;

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct KeyPoolConfig(pub BTreeMap<String, Vec<String>>);

pub const PRIMARY_KEY_REFERENCE: &str = "primary";

#[derive(Default)]
pub struct KeyPoolSet {
    pools: BTreeMap<String, SharedKeyPool>,
    missing: Vec<String>,
}

impl KeyPoolSet {
    pub fn from_secrets(config: &KeyPoolConfig, secrets: &Secrets) -> Self {
        let mut set = Self::default();
        for (provider, references) in &config.0 {
            let mut keys = Vec::new();
            for reference in references {
                match secrets.get(reference) {
                    Some(secret) => keys.push((reference.clone(), secret.to_string())),
                    None => set.missing.push(reference.clone()),
                }
            }
            set.pools
                .insert(provider.clone(), Arc::new(Mutex::new(KeyPool::new(keys))));
        }
        set
    }

    pub fn for_models(config: &KeyPoolConfig, secrets: &Secrets, models: &[ModelSpec]) -> Self {
        let mut set = Self::default();
        for model in models {
            let label = model.display_label().to_string();
            let Some(references) = config.0.get(&label) else {
                continue;
            };
            let mut keys = Vec::new();
            if !model.api_key.is_empty() {
                keys.push((PRIMARY_KEY_REFERENCE.to_string(), model.api_key.clone()));
            }
            for reference in references {
                match secrets.get(reference) {
                    Some(secret) => keys.push((reference.clone(), secret.to_string())),
                    None => set.missing.push(reference.clone()),
                }
            }
            set.pools
                .insert(label, Arc::new(Mutex::new(KeyPool::new(keys))));
        }
        set
    }

    pub fn from_vault(config: &KeyPoolConfig, vault: &Vault) -> Self {
        Self::from_secrets(config, &vault.load())
    }

    pub fn pool(&self, provider: &str) -> Option<SharedKeyPool> {
        self.pools.get(provider).cloned()
    }

    pub fn missing_references(&self) -> &[String] {
        &self.missing
    }

    pub fn quota_view(&self, now: Instant) -> BTreeMap<String, Vec<KeyStatus>> {
        self.pools
            .iter()
            .map(|(provider, pool)| (provider.clone(), lock_pool(pool).status(now)))
            .collect()
    }
}

impl KeyPoolSet {
    pub fn view(&self, now: Instant) -> BTreeMap<String, Vec<KeyView>> {
        self.quota_view(now)
            .into_iter()
            .map(|(label, statuses)| (label, statuses.iter().map(KeyView::from).collect()))
            .collect()
    }
}

impl fmt::Debug for KeyPoolSet {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("KeyPoolSet")
            .field("providers", &self.pools.keys().collect::<Vec<_>>())
            .finish()
    }
}
