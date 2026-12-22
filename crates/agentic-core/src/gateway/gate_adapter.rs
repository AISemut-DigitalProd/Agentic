use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard};

use super::approval::{ApprovalResolver, send_approval_request};
use super::error::GatewayError;
use super::platform::MessagePlatform;
use super::types::ChatId;
use crate::approval::{ConsentRequest, Grants};

#[derive(Debug, Default)]
struct State {
    next_id: u64,
    pending: HashMap<u64, ConsentRequest>,
    approved: HashMap<u64, ConsentRequest>,
    denied: Vec<u64>,
}

#[derive(Debug, Default)]
pub struct GateApprovals {
    state: Mutex<State>,
}

impl GateApprovals {
    pub fn request(
        &self,
        platform: &dyn MessagePlatform,
        chat: ChatId,
        consent: ConsentRequest,
    ) -> Result<u64, GatewayError> {
        let detail = format!("{} on {}", consent.tool, consent.host);
        let id = {
            let mut state = self.lock();
            state.next_id += 1;
            let id = state.next_id;
            state.pending.insert(id, consent);
            id
        };
        send_approval_request(platform, chat, id, &detail)?;
        Ok(id)
    }

    pub fn apply(&self, request_id: u64, grants: &mut Grants) -> bool {
        let Some(consent) = self.lock().approved.remove(&request_id) else {
            return false;
        };
        grants.allow_once = Some((consent.tool, consent.host));
        true
    }

    pub fn was_denied(&self, request_id: u64) -> bool {
        self.lock().denied.contains(&request_id)
    }

    fn lock(&self) -> MutexGuard<'_, State> {
        self.state
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }
}

impl ApprovalResolver for GateApprovals {
    fn resolve(&self, request_id: u64, approve: bool) -> bool {
        let mut state = self.lock();
        let Some(consent) = state.pending.remove(&request_id) else {
            return false;
        };
        if approve {
            state.approved.insert(request_id, consent);
        } else {
            state.denied.push(request_id);
        }
        true
    }
}
