use std::sync::Arc;

use super::driver::{AgentDriver, GateRequest, RunStatus, Submission};
use crate::approval::Grants;
use crate::gateway::{ChatId, GateApprovals, Gateway, IncomingMessage, MessagePlatform};

pub const BUSY_REPLY: &str = "Agen sedang sibuk. Coba lagi sebentar lagi.";

pub struct Dispatcher<P: MessagePlatform> {
    gateway: Arc<Gateway<P>>,
    driver: Arc<dyn AgentDriver>,
    approvals: Arc<GateApprovals>,
    chat: Option<ChatId>,
    approval_id: Option<u64>,
    approval_request: Option<GateRequest>,
    asked: Option<String>,
}

impl<P: MessagePlatform> Dispatcher<P> {
    pub fn new(
        gateway: Arc<Gateway<P>>,
        driver: Arc<dyn AgentDriver>,
        approvals: Arc<GateApprovals>,
    ) -> Self {
        Self {
            gateway,
            driver,
            approvals,
            chat: None,
            approval_id: None,
            approval_request: None,
            asked: None,
        }
    }

    pub fn ingest(&mut self, message: IncomingMessage) {
        self.chat = Some(message.chat);
        if self.driver.submit(&message.text) == Submission::Rejected {
            self.reply(message.chat, BUSY_REPLY);
        }
    }

    pub fn drive(&mut self) {
        let Some(chat) = self.chat else {
            return;
        };
        match self.driver.status() {
            RunStatus::Idle => self.deliver_answer(chat),
            RunStatus::Working => self.reset_prompts(),
            RunStatus::Approval(request) => self.drive_approval(chat, request),
            RunStatus::Question(text) => self.ask_once(chat, text),
        }
    }

    fn deliver_answer(&mut self, chat: ChatId) {
        self.reset_prompts();
        if let Some(answer) = self.driver.take_answer() {
            self.reply(chat, &answer);
        }
    }

    fn reset_prompts(&mut self) {
        self.approval_id = None;
        self.approval_request = None;
        self.asked = None;
    }

    fn drive_approval(&mut self, chat: ChatId, request: GateRequest) {
        let asked_for_this = self.approval_request.as_ref() == Some(&request);
        let Some(id) = self.approval_id.filter(|_| asked_for_this) else {
            self.request_approval(chat, request);
            return;
        };
        if self.approvals.apply(id, &mut Grants::default()) {
            self.reset_prompts();
            self.driver.allow();
        } else if self.approvals.was_denied(id) {
            self.reset_prompts();
            self.driver.deny();
        }
    }

    fn request_approval(&mut self, chat: ChatId, request: GateRequest) {
        let platform = self.gateway.platform();
        let sent = self
            .approvals
            .request(platform, chat, request.consent.clone(), &request.detail);
        match sent {
            Ok(id) => {
                self.approval_id = Some(id);
                self.approval_request = Some(request);
            }
            Err(_) => self.driver.deny(),
        }
    }

    fn ask_once(&mut self, chat: ChatId, text: String) {
        if self.asked.as_deref() == Some(text.as_str()) {
            return;
        }
        self.reply(chat, &text);
        self.asked = Some(text);
    }

    fn reply(&self, chat: ChatId, text: &str) {
        self.gateway.platform().send_text(chat, text).ok();
    }
}
