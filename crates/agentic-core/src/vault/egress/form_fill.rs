use std::fmt;

use serde::Serialize;

use super::error::EgressError;
use super::placeholder::placeholder_for;
use super::swapper::EgressSwapper;

const REDACTED_VALUE: &str = "[REDACTED]";

#[derive(Debug, Clone)]
pub struct LoginForm {
    pub host: String,
    pub username_selector: String,
    pub username_secret: String,
    pub password_selector: String,
    pub password_secret: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct FillStep {
    pub selector: String,
    pub secret_ref: String,
    pub placeholder: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct FillPlan {
    pub host: String,
    pub steps: Vec<FillStep>,
}

pub struct ResolvedFill {
    pub selector: String,
    value: String,
}

impl ResolvedFill {
    pub fn value(&self) -> &str {
        &self.value
    }
}

impl fmt::Debug for ResolvedFill {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("ResolvedFill")
            .field("selector", &self.selector)
            .field("value", &REDACTED_VALUE)
            .finish()
    }
}

impl FillPlan {
    pub fn for_login(form: &LoginForm, swapper: &EgressSwapper) -> Result<Self, EgressError> {
        let pairs = [
            (&form.username_selector, &form.username_secret),
            (&form.password_selector, &form.password_secret),
        ];
        let mut steps = Vec::new();
        for (selector, secret) in pairs {
            if !swapper.policy().is_allowed(secret, &form.host) {
                return Err(EgressError::HostNotAllowed {
                    secret: secret.clone(),
                    host: form.host.clone(),
                });
            }
            steps.push(FillStep {
                selector: selector.clone(),
                secret_ref: secret.clone(),
                placeholder: placeholder_for(secret),
            });
        }
        Ok(Self {
            host: form.host.clone(),
            steps,
        })
    }

    pub fn observation(&self) -> String {
        serde_json::to_string(self).unwrap_or_default()
    }

    pub fn resolve(
        &self,
        page_host: &str,
        swapper: &EgressSwapper,
    ) -> Result<Vec<ResolvedFill>, EgressError> {
        self.steps
            .iter()
            .map(|step| {
                Ok(ResolvedFill {
                    selector: step.selector.clone(),
                    value: swapper.resolve_secret(&step.secret_ref, page_host)?,
                })
            })
            .collect()
    }
}
