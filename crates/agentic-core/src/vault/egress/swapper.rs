use std::cmp::Reverse;
use std::sync::Arc;

use url::Url;

use super::encoded::secret_variants;
use super::error::EgressError;
use super::placeholder::placeholder_for;
use super::policy::EgressPolicy;
use super::source::CredentialSource;

pub struct EgressSwapper {
    source: Arc<dyn CredentialSource>,
    policy: EgressPolicy,
}

impl EgressSwapper {
    pub fn new(source: Arc<dyn CredentialSource>, policy: EgressPolicy) -> Self {
        Self { source, policy }
    }

    pub fn policy(&self) -> &EgressPolicy {
        &self.policy
    }

    pub fn resolve_secret(&self, secret_name: &str, host: &str) -> Result<String, EgressError> {
        if !self.policy.is_allowed(secret_name, host) {
            return Err(EgressError::HostNotAllowed {
                secret: secret_name.to_string(),
                host: host.to_string(),
            });
        }
        self.source
            .fetch(secret_name)
            .ok_or_else(|| EgressError::SecretUnavailable {
                secret: secret_name.to_string(),
            })
    }

    pub fn swap_text(&self, host: &str, text: &str) -> Result<String, EgressError> {
        let mut swapped = text.to_string();
        for name in self.policy.secret_names() {
            let placeholder = placeholder_for(name);
            if !swapped.contains(&placeholder) {
                continue;
            }
            let secret = self.resolve_secret(name, host)?;
            swapped = swapped.replace(&placeholder, &secret);
        }
        Ok(swapped)
    }

    pub fn swap_headers(
        &self,
        host: &str,
        headers: &[(String, String)],
    ) -> Result<Vec<(String, String)>, EgressError> {
        headers
            .iter()
            .map(|(name, value)| Ok((name.clone(), self.swap_text(host, value)?)))
            .collect()
    }

    pub fn swap_url(&self, url: &str) -> Result<String, EgressError> {
        let host = host_of_url(url)?;
        self.swap_text(&host, url)
    }

    pub fn redact_response(&self, text: &str) -> String {
        let mut known: Vec<(String, String)> = self
            .policy
            .secret_names()
            .filter_map(|name| Some((placeholder_for(name), self.source.fetch(name)?)))
            .flat_map(|(placeholder, secret)| {
                secret_variants(&secret)
                    .into_iter()
                    .map(move |variant| (placeholder.clone(), variant))
            })
            .collect();
        known.sort_by_key(|(_, variant)| Reverse(variant.len()));
        known
            .iter()
            .fold(text.to_string(), |redacted, (placeholder, variant)| {
                redacted.replace(variant.as_str(), placeholder)
            })
    }
}

pub fn host_of_url(url: &str) -> Result<String, EgressError> {
    Url::parse(url)
        .ok()
        .and_then(|parsed| parsed.host_str().map(str::to_string))
        .ok_or(EgressError::InvalidUrl)
}
