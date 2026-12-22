use std::future::Future;

use super::error::EgressError;
use super::swapper::EgressSwapper;
use crate::net::{FetchPolicy, web_extract};

const REPORT_LABEL: &str = "web_extract";

pub async fn guarded_web_extract(
    swapper: &EgressSwapper,
    url: &str,
    policy: &FetchPolicy,
) -> String {
    guarded_report(swapper, url, |target| async move {
        web_extract(&target, policy).await
    })
    .await
}

pub async fn guarded_report<Fetch, Pending>(
    swapper: &EgressSwapper,
    url: &str,
    fetch: Fetch,
) -> String
where
    Fetch: FnOnce(String) -> Pending,
    Pending: Future<Output = Result<String, String>>,
{
    let target = match swapper.swap_url(url) {
        Ok(swapped) => swapped,
        Err(EgressError::InvalidUrl) => url.to_string(),
        Err(error) => return format!("{REPORT_LABEL} '{url}' error: {error}"),
    };
    match fetch(target).await {
        Ok(body) => swapper.redact_response(&format!("{REPORT_LABEL} '{url}':\n{body}")),
        Err(error) => swapper.redact_response(&format!("{REPORT_LABEL} '{url}' error: {error}")),
    }
}
