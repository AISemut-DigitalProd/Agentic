use super::approval::ApprovalResolver;
use super::types::ChatId;
use crate::parental::{ApprovalQueue, ParentSession};

pub struct ParentalResolver {
    queue: ApprovalQueue,
    session: ParentSession,
    clock: Box<dyn Fn() -> u64 + Send + Sync>,
}

impl ParentalResolver {
    pub fn new(
        queue: ApprovalQueue,
        session: ParentSession,
        clock: impl Fn() -> u64 + Send + Sync + 'static,
    ) -> Self {
        Self {
            queue,
            session,
            clock: Box::new(clock),
        }
    }
}

impl ApprovalResolver for ParentalResolver {
    fn resolve(&self, _chat: ChatId, request_id: u64, approve: bool) -> bool {
        self.queue
            .resolve(&self.session, (self.clock)(), request_id, approve)
            .is_ok()
    }
}
